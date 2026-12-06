# 13 — 브레인 프로토콜 복사(불채택)와 가시 목록 O(n²) 스캔(채택)

## 목적

`worklog/12` 에서 브레인 AI 몹이 Goal AI 몹의 1.3–3.6배 비용이며, villager 의 경우
브레인이 몹·틱당 3 736 ns 로 차이의 92 % 를 설명함을 확인했다. 남은 질문은 "그 3 736 ns 가
어디에 쓰이는가"였다. 이 작업은 두 갈래로 나눠 진행했다.

1. 브레인 틱 프로토콜의 노드 복사·되쓰기 오버헤드를 제거해 본다.
2. 그 과정에서 발견한 가시 목록 스캔의 O(n²) 를 고친다.

## 실험 1 — 브레인 노드 복사·되쓰기 제거: 측정 후 **불채택**

### 계측

`mob_bench` 에 임시 계측을 넣고 villager 1 000마리 200틱(몹·틱 200 000회)을 돌려
헬퍼별 **호출 횟수**를 셌다. `Instant::now()` 로 잰 나노초는 계측 자체의 오버헤드가
지배적이어서(아래 "교훈" 참조) 비율 근거로 쓰지 않았다.

| 헬퍼 | 몹·틱당 호출 | 비고 |
|---|---:|---|
| `node_copy` | 50.2 | `Node` 128 B(`Behavior` 80 B) 전체를 값 복사 |
| `alive` | 33.3 | `exists()` + `mob_ref()` = 조회 4회 |
| `check_all` | 23.2 | 메모리 요구 조건 |
| `trigger` | 17.1 | 그 자체가 `node_copy` 를 한 번 더 호출 |
| `write` | 14.8 | `trigger` 끝에서 **변경이 없어도** 되씀 |
| `children` | 2.1 | 16칸 고정 배열 |

OneShot 노드 하나는 틱마다 `try_start` → `trigger` → `tick_or_stop` → `do_stop` 에서
`node_copy` 를 4번 호출했다.

### 구현

- `try_start` / `tick_or_stop` / `do_stop` 가 shape 만 필요할 때는 `node_shape` 로
  제자리에서 읽고, OneShot 은 아무것도 복사하지 않는다.
- `trigger` 는 `Node` 대신 `Behavior` 만 복사하고, `b` 를 실제로 변경하는 `_ => one_shot`
  분기에서만 되쓴다. 나머지 네 분기는 건드리지 않는 사본으로 분기만 한다.
- `alive` 는 `t.ents.mob(t.id).is_some_and(|m| m.brain.is_some())` 로 조회를 절반으로 줄인다
  (`brain/mod.rs` 의 로컬 `alive` 과 같은 형태).

`Cond`(`fn(&mut Tick) -> bool`)가 프로토콜에 재진입하는 경로는 없음을 확인했다
(`behavior::trigger` / `try_start` / `do_stop` 의 외부 호출자는 `brain/mod.rs` 와
`refresh_brain` 뿐). 따라서 되쓰기 제거가 관측 동작을 바꿀 수 없다.

### 검증

- 상태 해시: villager / piglin / wandering_trader / goat / sniffer / armadillo / zombie / cow
  **8종 모두 기준선과 동일**.
- ABBA 순서 5짝(각 10회) 교대 측정, 중앙값:

| 종류 | 기준선 | 개선 | 관측 배율 |
|---|---:|---:|---:|
| villager | 7.225 ms | 7.085 ms | 1.020× |
| piglin | 10.375 ms | 10.320 ms | 1.005× |
| **cow (대조군)** | 3.250 ms | 3.205 ms | **1.014×** |

### 대조군이 드러낸 편향

cow 는 브레인을 전혀 쓰지 않으므로 이 변경이 영향을 줄 수 없다. 그런데 1.014× 가 나왔다.
즉 이 측정에는 개선 바이너리에 유리한 **약 +1.4 % 의 체계적 편향**이 있었다. 보정하면
villager 1.006×, piglin 0.991× 로, **측정 가능한 이득이 없다**.

### 결론

**불채택. `behavior.rs` 를 원본으로 되돌렸다.** 제거한 작업 자체가 이미 쌌다. 노드가 L1 에
뜨거워 있고 128 B 복사는 2–3 ns 였다. 계측된 나노초(예: `node_copy` 402.9 ms)는
`Instant::now()` 2회 ≈ 40 ns × 1 004만 회로 거의 전부 설명된다.

## 실험 2 — `PrepareRam` 의 가시 목록 O(n²) 스캔: **채택**

### 결함

`crates/soulshale-game/src/mob/fam/brainy/goat.rs` 의 `PrepareRam::start`:

```rust
let list = brain_ref(t).entities(M::NearestVisibleLivingEntities).to_vec();
for id in list {
    if ram_targetable(t, id) && sensing::visible_contains(t, id) { chosen = Some(id); break; }
}
```

`visible_contains` 는 목록에서 `id` 를 `position` 으로 찾는다. 그런데 `id` 는 방금 그
목록에서 꺼낸 원소다. 즉 목록 길이가 n 이면 n × O(n) = **O(n²)** 비교이고, `to_vec()`
할당도 매번 있다. `ram_targetable` 은 염소가 아닌 대상에 대해 통과하므로, 염소 무리 안에
다른 몹이 섞이면 그대로 발현한다.

### 수정

`sensing.rs` 에 `visible_find_closest_mut` 을 추가했다. `with_visible` 이 이미
`(&mut Tick, &mut Visible)` 를 함께 넘기므로, 가변 틱이 필요한 필터(`ram_targetable` →
`sensing::test` → `has_line_of_sight` 가 틱 캐시에 쓴다)를 목록 사본 없이 한 번의 순회로
돌릴 수 있다. 순서와 `sees` 캐시는 `visible_find_closest` 과 동일하다.

`goat.rs` 는 다음으로 바뀐다:

```rust
if let Some(target) = sensing::visible_find_closest_mut(t, ram_targetable) {
    choose_ram_position(t, target, candidate, reached_at);
}
```

### 측정 — 마이크로 벤치마크

`brain/tests.rs` 의 `visible_list_scan_bench`(`#[ignore]`). 목록 길이 n 을 늘리며
"원소마다 `visible_contains`"와 "한 번 순회"를 비교했다. 두 변형 모두 같은 방식으로
메모리를 다시 채우고, 그 비용은 별도로 재서 빼냈다. 모든 원소가 필터를 통과하고 마지막
원소만 가시로 표시해, 두 변형 모두 목록 전체를 걷는다.

| n | 원소별 스캔 | 한 번 순회 | 배율 |
|---:|---:|---:|---:|
| 32 | 486.1 ns | 48.0 ns | 10.1× |
| 64 | 1 356.8 ns | 91.3 ns | 14.9× |
| 128 | 3 836.2 ns | 133.5 ns | 28.7× |
| 256 | 12 114.2 ns | 306.4 ns | 39.5× |
| 512 | 37 850.3 ns | 632.6 ns | 59.8× |
| 1024 | 133 592.0 ns | 1 284.1 ns | **104.0×** |

n 이 2배가 될 때 원소별 스캔은 3.13–3.53배(O(n²)), 한 번 순회는 2.03–2.30배(O(n))로
늘어난다.

### 엔드투엔드 비중 — 정직한 한계

`mob_bench` 1 000마리(3블록 간격)에서 가시 목록은 약 113개다. `PrepareRam` 은 염소마다
돌진 주기당 한 번만 시작하므로, 200틱 실행에서 이 스캔의 몹·틱당 비중은 약 0.15 % 다.
그래서 엔드투엔드 p50 은 잡음 범위 안에 있다.

| 시나리오 | 기준선 p50 | 수정 후 p50 | 상태 해시 |
|---|---:|---:|---|
| goat | 4.97 ms | 4.86 ms | `acc3dc09ffaf9d8a` (동일) |
| goat,cow | 6.92 ms | 6.48 ms | `779aa1d0747c97ed` (동일) |
| goat,zombie | 7.11 ms | 7.22 ms | `2ec827dfa5b1e79b` (동일) |
| villager | 6.89 ms | 7.33 ms | `d5603f90b66c6e0b` (동일) |
| cow | 3.11 ms | 3.38 ms | `ffdb115a190f8e46` (동일) |

**엔드투엔드 수치는 이 수정의 이득을 보여 주지 못한다.** 채택 근거는 마이크로 벤치마크의
복잡도 개선(104× at n=1024)과, 밀집 군중에서 비용이 이차로 늘어난다는 구조적 사실이다.
기본 호환 프로필의 동작은 바뀌지 않는다.

### 검증

- **동등성 시험** `visible_find_closest_mut_matches_the_per_entry_scan`:
  n ∈ {0, 1, 2, 5, 17, 64} × 가시 캐시 패턴 5종(전부 가시 / 전부 불가시 / 교차 /
  가운데만 가시 / 미검사) × 필터 3종(전부 통과 / 첫 원소 거부 / 둘째 원소 거부)
  = 90조합에서 기존 스캔과 결과가 같음을 확인.
- **변이 시험 2개**:
  - A — 필터 무시(`if sees(t, v, i)`): `n 1, sight pattern 0, rejecting entry 0` 에서 실패.
  - B — `sees` 생략(`if filter(t, id)`): `n 1, sight pattern 1, rejecting entry 1` 에서 실패.
- `soulshale-game --lib`: **558 passed, 0 failed, 11 ignored**(신규 동등성 시험 1개 +
  신규 벤치마크 1개 포함).
- 5개 크레이트 전체 회귀: game 558 / net 30 / storage 73 / plugin-host 17 / world 18,
  실패 0.

## 교훈 (측정 방법)

1. **`Instant::now()` 계측은 호출 수백만 회가 되면 측정 대상을 덮는다.** 한 번의 래핑이
   20–40 ns 를 더하고, `node_copy` 를 1 004만 회 감싸면 400 ms 가 나온다. 이 값은
   `node_copy` 의 비용이 아니라 계측기의 비용이었다. **호출 횟수만** 오버헤드 없이 믿을 수
   있다. 이 때문에 1 900 ns 의 절감 추정치는 실제 145 ns 였다.
2. **대조군을 반드시 함께 잰다.** 변경이 절대 영향을 줄 수 없는 시나리오를 같은 ABBA 순서로
   재야 한다. cow 가 1.014× 를 보인 것이 +1.4 % 편향을 드러냈고, 이것이 없었으면
   villager 의 1.020× 를 실제 이득으로 잘못 보고했을 것이다. 단일 실행 비교에서는
   순서 편향 때문에 브레인을 쓰지 않는 zombie·cow 조차 +7~8 % 가 나왔었다.
3. **마이크로 벤치마크는 원래 코드의 형태를 정확히 재현해야 한다.** 첫 버전은 필터를
   `e == want` 로 잡아 거의 항상 거짓이었고, `visible_contains` 가 한 번만 호출되어
   O(n²) 가 발현되지 않았다(1.6–2.2× 로 잘못 측정). 필터를 항상 참으로 바꾸고
   가시 캐시를 마지막 원소만 1 로 설정하자 10–104× 가 나왔다.

## 남은 문제

- 브레인 AI 의 큰 몹·틱당 비용(3 700 ns)은 프로토콜이 아니라 **실제 행동 로직**
  (`one_shot` 본문, `check_extra`, 센서)에 있다. 이를 줄이려면 개별 행동의 알고리즘을
  보거나 실행 빈도를 바꿔야 하는데, 후자는 기본 호환 프로필에서 허용되지 않는다.
- 센서 경로의 순수 최적화 후보(미측정): `sensor.rs` 의 `living_in` /
  `nearest_players` / `nearest_items` 가 센서 틱마다 `Vec<(f64, EntityId)>` 등을 새로
  할당한다. `MobContext` 의 기존 스크래치 버퍼(`ids`, `boxes`, `colliders`) 관례를 따라
  재사용할 수 있다. 예상 이득은 1–3 % 수준으로 추정되며 **아직 측정하지 않았다.**
- `nearest_players` 의 `sort_by` 는 바닐라의 안정 정렬을 유지한다. `sort_unstable_by` 로
  바꾸면 동률 순서가 달라져 관측 동작이 바뀌므로 기본 프로필에서는 불가능하다.
- `piglin.rs` 의 `anger_nearby_piglins` 도 `visible_contains` 를 플레이어 이벤트마다
  부른다(돼지린 × 가시 목록 길이). 틱 핫패스는 아니어서 후순위.
- `goat` 의 p99 가 78–105 ms 로 p50 의 16–20배다. 원인은 확인하지 못했다. `PrepareRam`
  스캔과 무관함은 확인했다(순수 염소 시나리오에서 스캔이 발현되지 않는데도 p99 가 그대로다).
