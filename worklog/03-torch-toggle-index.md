# 03 — 레드스톤 토치 번아웃 기록: 차원 전체 스캔 제거

날짜: 2026-12-05
대상: `crates/soulshale-game/src/level/mod.rs`, `block/redstone/torch.rs`,
`block/redstone/tests.rs`

## 목적

토치 번아웃(60틱 안에 8번 꺼지면 160틱 동안 꺼진 채로 있음)의 기록이
**차원 전체의 평면 리스트**였다. 토치 틱마다 이 리스트 전체를 스캔하므로
토치가 많아질수록 토치 틱 하나가 O(T) 가 되고, 틱당 토치 틱이 T번이므로
전체가 **O(T²)** 가 된다. 레드스톤 시계·자동 농장이 있는 서버에서
틱 시간이 토치 수의 제곱으로 증가한다.

## 기존 구현의 문제

```rust
// level/mod.rs
pub(crate) torch_toggles: Vec<(BlockPos, i64)>,   // 차원 전체, 오래된 순

// torch.rs — tick() 마다
let expired = level.torch_toggles.iter()
    .take_while(|(_, when)| now - when > RECENT_TOGGLE_TIMER)
    .count();
level.torch_toggles.drain(..expired);

// torch.rs — toggled_too_frequently() 마다
level.torch_toggles.iter()
    .filter(|(p, _)| *p == pos)      // ← 전체를 끝까지 순회
    .take(MAX_RECENT_TOGGLES)
    .count() >= MAX_RECENT_TOGGLES
```

- `filter` 는 `take` 와 달리 **일치하는 항목이 8개 있어도 리스트 끝까지** 돈다.
- `drain` 은 매 토치 틱마다 만료된 접두사를 찾으려고 리스트를 다시 훑는다.
- 따라서 토치 T개가 모두 기록을 가진 경우 틱당 T × (리스트 길이) 번의 비교가 일어난다.

## 구현한 변경

Vanilla 와 같은 **위치별 맵**으로 구조를 바꿨다.

```rust
// level/mod.rs
pub(crate) torch_toggles: FxHashMap<BlockPos, VecDeque<i64>>,
pub(crate) torch_toggle_sweep: i64,
```

- `toggled_too_frequently`: `entry(pos).or_default()` 후 그 위치의 리스트만 만료·판정한다.
  해시 조회 1회 + 최대 8개 항목.
- `tick`: 64틱마다 `sweep` 로 **아무도 다시 읽지 않는 위치**의 리스트를 일괄 제거한다.
  이 스윕이 없으면 한 번이라도 토글한 토치 위치마다 맵 항목이 영영 남는다.
- `tick` 안의 위치별 만료를 제거했다. `toggled_too_frequently` 가 조회 전에 만료시키므로
  동작은 같고 해시 조회만 한 번 줄어든다.

### 동작 동등성 근거

- 원본 `filter(p == pos).take(8).count() >= 8` ≡ `len() >= 8`.
- 원본의 전역 접두사 만료는 삽입 순서 = 시간 순서 덕에 "만료된 항목 전체"와 같다.
  위치별 만료는 조회 시점에 같은 `now` 로 수행하므로 판정 결과가 같다.
- 원본은 `tick` 시작에서 만료하고 `toggled_too_frequently` 에서 `push` 후 셌다.
  새 구현은 만료 → `push` → `len` 순서다. 새로 넣은 항목은 나이가 0이라
  어느 순서든 세어지므로 결과가 같다.
- `add=false` 경로는 `push` 가 없으므로 순서 차이가 없다.

**동작 변경 없음.** 순수 최적화이며 프로필·규칙 카탈로그 변경 없음.

## 검증

### 동등성 시험 (신규 4개, `torch.rs` tests)

- `the_position_map_answers_like_the_flat_list`
  — **옛 평면 리스트 알고리즘을 테스트 안에 참조 구현으로 옮겨 두고**, 4 000 라운드
  동안 위치 6개 × 시간 간격 × `add` 플래그를 섞어 두 구현의 반환값을 모두 비교한다.
  라운드마다 시간 간격은 대부분 0–3틱(만료 경계 60틱 근처의 모든 나이를 훑기 위해),
  17라운드마다 0–119틱(리스트 전체 만료)이다.
  번아웃이 실제로 일어났는지(`burnt_out > 0`)와 항상 일어나지는 않는지를 함께 확인한다.
- `a_toggle_is_inside_the_window_up_to_sixty_ticks`
  — 나이 60틱은 창 안, 61틱은 창 밖. 경계값 고정.
- `the_sweep_drops_the_positions_that_stopped_toggling`
  — 스윕이 만료된 위치만 지우고, 살아 있는 위치의 기록은 보존하며,
    그 뒤의 판정 결과를 바꾸지 않는지 확인.
- `a_burnt_out_torch_does_not_burn_out_its_neighbour`
  — 실제 블록으로 토치 2개를 세워 한쪽만 9주기 토글시킨다.
    8회 토글한 쪽은 꺼진 채로 남고, 3회 토글한 옆 토치는 켜진 상태를 유지한다.
    위치별로 카운터가 섞이지 않음을 종단 간으로 확인한다.

```
running 4 tests
test block::redstone::torch::tests::a_burnt_out_torch_does_not_burn_out_its_neighbour ... ok
test block::redstone::torch::tests::a_toggle_is_inside_the_window_up_to_sixty_ticks ... ok
test block::redstone::torch::tests::the_position_map_answers_like_the_flat_list ... ok
test block::redstone::torch::tests::the_sweep_drops_the_positions_that_stopped_toggling ... ok
test result: ok. 4 passed; 0 failed
```

### 변이 시험 (시험이 실제로 결함을 잡는지 확인)

| 변이 | 검출 여부 | 잡은 시험 |
|---|---|---|
| `toggled_too_frequently` 에서 `expire` 제거 | 검출 | `the_position_map_answers_like_the_flat_list` (round 23) |
| `expire` 경계 `> 60` → `> 59` | **처음엔 미검출** → 보강 후 검출 | `a_toggle_is_inside_the_window_up_to_sixty_ticks`, `the_position_map_answers_like_the_flat_list` |
| `len >= 8` → `len > 8` | 검출 | 위 2개 + `the_sweep_drops_the_positions_that_stopped_toggling` |

변이 2가 처음에 통과한 것이 중요한 발견이다. 무작위 시간 간격이 0–24틱이라
`now - when == 60` 이 정확히 나오는 경우가 거의 없었다.
간격 분포를 좁히고 경계 시험을 추가한 뒤에야 잡혔다.
**교훈: 무작위 차등 시험은 경계값을 우연히 밟게 해서는 안 된다.**

### 성능 (신규 `#[ignore]` 벤치마크 `torch_toggles_bench`)

`cargo test -p soulshale-game --profile release-fast --lib -- --ignored torch_toggles_bench --nocapture`

부하: 32×32 = **1 024개 토치**, 각 토치의 받침 블록을 9틱 주기로
레드스톤 블록 ↔ 돌로 전환(위상 staggered). 토치마다 9틱에 1번 꺼지므로
60틱 창 안에 6번 — 번아웃(8회) 바로 아래다. 768틱 측정.
두 구현 모두 **174 990회 받침 전환, 번아웃 0**으로 작업량이 동일하다.

기준선은 `torch.rs` + `level/mod.rs` 만 `git stash` 로 되돌려 같은 벤치마크를
실행해 확보했다.

#### 측정 방법: 교대(paired) 실행

처음에는 기준선 3회 → 개선 후 3회를 **연달아** 측정했다.
그런데 시간이 지난 뒤 같은 개선 후 코드를 다시 측정하니
평균 틱이 325 µs → 388–412 µs 로 **25% 흔들렸다.**
연달아 측정하는 방식은 시간 창이 달라서 머신 상태(다른 작업, 캐시, 주파수)를
통제하지 못한다. 그래서 두 빌드를 각각 별도 실행 파일로 만들어
**워밍업 1회씩 후 기준선 → 개선 후를 5짝 교대로** 실행했다.

| 지표 | 평면 리스트 (5짝 평균) | 위치별 맵 (5짝 평균) | 배율 |
|---|---:|---:|---:|
| 평균 틱 | 1 015.6 µs | 315.6 µs | **3.22×** |
| p50 | 970.2 µs | 289.5 µs | **3.35×** |
| p95 | 1 451.4 µs | 446.6 µs | **3.25×** |
| p99 | 2 101.6 µs | 914.0 µs | **2.30×** |
| 최대 (중앙값) | 3 907.6 µs | 1 530.4 µs | **2.55×** |

짝별 평균 틱:

```
짝 1: 기준선 1052.100µs  개선 302.497µs  → 3.48×
짝 2: 기준선 1031.968µs  개선 308.486µs  → 3.35×
짝 3: 기준선  953.990µs  개선 329.202µs  → 2.90×
짝 4: 기준선 1026.630µs  개선 308.533µs  → 3.33×
짝 5: 기준선 1013.201µs  개선 329.351µs  → 3.08×
```

**다섯 짝 모두에서 개선 후가 빨랐고, 배율 범위는 2.90–3.48× 였다.**

#### 최대 틱 스파이크 (원인 미확정)

기준선 5회 중 **2회에서 13.2 / 13.3 ms** 스파이크가 관측됐고,
개선 후 5회에서는 **모두 1.76 ms 이하**였다.
연달아 측정했던 초기 실행에서도 기준선 13.61 ms, 개선 후 12.17 ms 스파이크가
각 1회씩 관측됐다.

스파이크는 두 구현 모두에서 나타나므로 이 변경이 원인이 아니다.
**스파이크의 원인은 확인하지 못했다.** 프로세스 첫 실행의 캐시·페이지 폴트,
또는 측정 머신의 다른 작업으로 추정하지만 검증하지 않았다.
기준선에서 더 자주 관측된 것도 표본 5짝으로는 결론을 낼 수 없다.

#### 64틱 스윕의 비용

벤치마크가 64틱 주기 내 위치별 평균 틱 시간을 출력한다.
개선 후 실행에서 최저 약 280–315 µs, 최고 약 467–620 µs
→ **스윕 1회당 대략 150–300 µs**.
1 024개 맵 항목 순회 + 각 `VecDeque` 의 힙 버퍼 접근(캐시 미스)이 지배적이다.
64틱에 1회이므로 틱당 2–5 µs 로 amortize 되며, 평균 틱 316 µs 의 1–2% 수준이다.
**추가 최적화하지 않기로 했다.** 1–2%를 위해 인라인 링 버퍼를 넣으면
복잡도 대비 효과가 부족하다.

#### 측정하지 않은 것

- 실제 서버 틱에서 이 경로가 얼마나 타는지는 측정하지 않았다.
  토치 1 024개가 동시에 9틱 주기로 토글하는 것은 극단적 시나리오이며,
  일반 서버에서는 이득이 훨씬 작을 수 있다.
- CPU 캐시 미스, 할당량, 메모리 사용량은 측정하지 않았다.
  `FxHashMap<BlockPos, VecDeque<i64>>` 는 위치마다 힙 할당 1개를 갖는다.
- 멀티코어 확장성은 이 벤치마크의 대상이 아니다(단일 스레드 틱).

## 벤치마크를 만들면서 고친 실수 2건

1. **첫 설계가 틀렸다.** 모든 토치를 동시에 4틱 주기로 전환했더니 전부 8회 토글되어
   번아웃했고(409 600 unlit 판독), 정작 토글 기록 경로를 전혀 측정하지 못했다.
   번아웃하지 않는 9틱 주기로 다시 설계했다. **작업량이 같아야 비교가 성립한다.**
2. `set_block` 은 **상태가 바뀌지 않으면 `false`** 를 돌려준다.
   마지막에 모든 받침을 돌로 되돌리는 단계에서 이미 돌인 자리에 assert 가 걸려 실패했다.

## 한계와 남은 문제

- 스윕이 맵 전체를 순회하는 비용(1 024 항목에서 150–300 µs)은 남아 있다.
- 토치 수가 수천 개를 넘으면 스윕이 눈에 띄는 주기적 스파이크가 된다.
  필요하면 스윕을 "맵 크기가 임계값을 넘을 때만" 으로 바꾸거나,
  8칸 인라인 링 버퍼로 바꿀 수 있다. **현재는 하지 않았다.**
- **측정 방법의 교훈**: 연달아 측정한 초기 수치(평균 3.04×)와
  교대 측정한 최종 수치(3.22×)가 다르다. 머신 상태가 시간에 따라 흔들리므로
  이후 모든 성능 비교는 **교대(paired) 실행**로 한다.
  이 원칙을 `worklog/00-environment-and-baseline.md` 에도 반영해야 한다.
  (아직 반영하지 않았다.)

## 출처·라이선스

- Vanilla 의 `RedstoneTorchBlock.RECENT_TOGGLES` 가 `Map<BlockPos, List<Long>>` 라는
  사실(공개된 게임 동작)을 구조 선택의 근거로 삼았다.
  **Vanilla 코드를 복제하지 않았고**, `VecDeque` + `FxHashMap` + 64틱 스윕은
  이 저장소의 기존 패턴(`EntityStore` 의 `SectionIndex`, `PoiManager` 의 컬럼 인덱스)을
  따른 독자 구현이다.
- 외부 코드 이식 없음.
