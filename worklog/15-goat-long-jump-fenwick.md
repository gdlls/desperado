# 15 — goat 롱점프 후보 추첨 O(n²) → Fenwick O(log n) (채택)

## 목적

`worklog/14` 가 남긴 질문 두 가지에 답한다.

1. goat 이 틱당 6회 경로 탐색을 하는 호출 지점은 어디인가.
2. 탐색당 고정 비용 ~13 µs 의 출처는 무엇인가.

두 번째는 **틀린 추정**이었고, 그 과정에서 첫 번째 질문의 답이 예상과 달랐다. 그리고 그
계측이 goat 비용의 진짜 큰 항목을 드러냈다.

## 계측 1 — 경로 탐색을 호출 지점별로 센다

`nav.rs` 의 공개 진입점 4개(`create_path_to`, `create_path_to_any`, `create_path_within`,
`request_path_to`)에 `#[track_caller]` 를 걸고 `Location::caller()` 로 지점별 슬롯에
탐색 횟수·방문 노드·`reached` 여부·소요 시간을 쌓았다. `worklog/13` 의 교훈대로 나노초
누적은 17만 회 수준에서만 썼다(계측기 비용 ~50 ns 가 2.4 µs 대비 2 %).

goat 1 000마리 500틱(`MOBS=goat`, `COUNT=1000`, `TICKS=500`):

| 호출 지점 | 탐색 | 방문 노드 | unreached | nopath | bypass | ms | µs/탐색 |
|---|---:|---:|---:|---:|---:|---:|---:|
| `goat.rs` `pick_candidate` | **173 737** | 810 834 | 0 | 0 | 0 | 406.9 | 2.34 |
| `brain/behavior/run.rs:419` | 4 638 | 29 572 | 0 | 0 | 950 | 32.2 | 6.93 |
| `brain/behavior/run.rs:441` | 302 | 0 | 0 | 0 | 302 | 0.0 | 0.00 |

**goat 경로 탐색의 97.3 % 는 `pick_candidate` 한 곳에서 나온다.** 그리고 전부
`reached == true` 다. 즉 **탐색은 성공하고 결과는 버려진다.**

`pick_candidate` 는 "이 위치까지 걸어갈 수 있으면 점프할 필요가 없다"를 판정하려고
탐색을 돌린다:

```rust
let path = nav::create_path_within(t, pos, 0, 8.0);
if path.is_none_or(|p| !p.reached) { *chosen = Some(jump); ... return; }
```

바닐라 `LongJumpGoal.prepareLongJump` 도 같은 판정을 하므로 **동작은 충실하다.** 버려지는
탐색은 바닐라도 버린다.

### `worklog/14` 의 추정 정정

`worklog/14` 는 "탐색당 고정 비용 ~13 µs(방문 노드 4.7개)" 라고 적었다. **실측은
2.34 µs 였다.** 13 µs 는 탐색 수와 틱 시간에서 역산한 추정치였고, 실측과 5.6배 차이난다.
경로 탐색 전체가 goat 시간의 8.8 % 일 뿐이므로, **goat 의 p99 꼬리는 경로 탐색으로
설명되지 않는다.**

### 확인한 비결함 — `took_path`

`create_path_limited` 는 성공한 탐색마다 `nav.took_path()` 로 `target_pos` / `reach_range` /
`reset_stuck_timeout()` 을 쓴다. 프로브(`pick_candidate` 처럼 경로를 버리는 호출)에도
적용되므로 바닐라와 다른지 확인했다.

Leaf 의 Kaiiju 비동기 경로 탐색 패치가 원본 컨텍스트로 보여 준다:

```java
if (path != null && path.getTarget() != null) {
    this.targetPos = path.getTarget();
    this.reachRange = reachRange;
    this.resetStuckTimeout();
}
```

바닐라 `PathNavigation.createPath` 가 **실제로** 이 세 줄을 실행한다. Soulshale 의
`took_path` 는 바닐라와 동일하므로 **결함 아님**으로 종결한다.
([Leaf 0101-Petal-Async-Pathfinding.patch](https://github.com/Winds-Studio/Leaf/blob/998bc1e9/leaf-server/minecraft-patches/features/0101-Petal-Async-Pathfinding.patch))

## 계측 2 — goat 롱점프 비용 배분

`goat.rs` 의 `pick_candidate` / `weighted_pick` / `acceptable_landing` / `optimal_jump` 에
호출 횟수와 시간을 쌓았다. goat 1 000마리 500틱, 총 4 899.2 ms:

| 항목 | 호출 | ms | 비중 | 회당 |
|---|---:|---:|---:|---:|
| `optimal_jump` | 173 760 | 687.3 | 14.0 % | 3.95 µs |
| **`weighted_pick`** | **1 925 840** | **682.9** | **13.9 %** | **355 ns** |
| 경로 탐색 | 178 677 | 439.1 | 9.0 % | 2.4 µs |
| `acceptable_landing` | 1 925 840 | 161.1 | 3.3 % | 84 ns |
| 소계 | | 1 970.4 | 40.2 % | |
| 나머지(브레인 틱·센서·이동·충돌) | | 2 928.8 | 59.8 % | |

그 밖의 카운터:

| 카운터 | 값 |
|---|---:|
| `pick_candidate` 호출 | 1 448 |
| 루프 반복 (= `weighted_pick` 호출) | 1 925 840 |
| `acceptable_landing` 거부 | 1 752 080 (91 %) |
| `optimal_jump` 가 `None` | 23 |
| `LongJump::start` 호출 | 1 448 |
| 후보 푸시 | 1 925 840 (= 1 330 × 1 448) |

`1 448 × 1 330 = 1 925 840` 이다. 즉 **`pick_candidate` 는 호출마다 후보 1 330개를 전부
소진한다.** `LongJump::start` 가 염소마다 11×11×11−1 = 1 330개를 채우고,
`pick_candidate` 는 `while !jump_candidates.is_empty()` 로 하나씩 뽑는다.

## 결함 — `weighted_pick` 의 O(n²)

```rust
fn weighted_pick(t: &mut Tick<'_, '_>) -> Option<BlockPos> {
    let total: i64 = state(t.mob_ref()).jump_candidates.iter().map(|c| i64::from(c.1)).sum();  // O(n)
    if total <= 0 { state_mut(t.mob()).jump_candidates.clear(); return None; }
    let mut roll = i64::from(t.env.random.next_int_bounded(i32::try_from(total).unwrap_or(i32::MAX)));
    let s = state_mut(t.mob());
    let mut index = 0;
    for (i, c) in s.jump_candidates.iter().enumerate() {                              // O(index)
        roll -= i64::from(c.1);
        if roll < 0 { index = i; break; }
    }
    Some(s.jump_candidates.remove(index).0)                                          // O(n) memmove
}
```

추첨 1회마다 O(n) 작업이 세 번(합산, 스캔, `Vec::remove`)이고, `pick_candidate` 는 이를
n = 1 330번 반복한다. **소진 1회당 O(n²) = 177만 연산**, 500틱 동안 1 448회 소진하므로
전체 25억 연산이다. 실측 682.9 ms 가 이것이다.

## 수정 — Fenwick 트리로 O(log n)

`crates/soulshale-game/src/mob/fam/brainy/mod.rs` 에 `JumpCandidates` 를 추가하고
`State.jump_candidates` 의 타입을 바꿨다. `jump_candidates` 는 `goat.rs` 에서만 쓰이고
NBT 에 저장되지 않으므로(`load` 는 `screaming`/뿔만 읽는다) 타입 변경이 직렬화에 영향이 없다.

- 아직 뽑히지 않은 가중치를 **Fenwick 트리**(`tree: Vec<i64>`, `slots.len() + 1` 칸)에 둔다.
- `total` 은 증분으로 유지한다(뽑힌 가중치를 뺀다).
- `find(roll)` 는 트리 하강으로 "누적합이 `roll` 을 넘는 첫 칸"을 O(log n) 에 찾는다.
- 뽑힌 칸은 **자리를 지킨 채 가중치 0** 이 된다. `Vec::remove` 처럼 뒤 칸을 밀지 않는다.

### 동등성 근거

1. `total` 은 남은 가중치의 합으로 항상 같다 → `next_int_bounded(total)` 의 난수 드로우가 같다.
2. 원본 순서에서 뽑힌 칸의 가중치는 0 이므로 누적합이 그 칸에서 변하지 않는다. 따라서
   "누적합이 `roll` 을 넘는 첫 칸"은 뽑힌 칸이 될 수 없고, 남은 칸 중 원본과 같은 원소다.
3. 남은 원소들의 **상대 순서**가 유지된다(`remove` 도 유지한다).
4. 모든 가중치는 `dist_sqr(p).ceil()` (p ≠ me) 이므로 **1 이상**이다. 따라서
   `total == 0` ⟺ 남은 칸 0 개이고, 원본의 `clear()` 분기와 정확히 대응한다.

### 구현 중 잡힌 실제 버그

첫 구현은 `drain()` 이 트리를 비웠고, `pick` 의 지연 `seal()` 안전망
(`tree.len() != slots.len() + 1` 이면 재구축)이 **뽑힌 후보를 되살렸다.** 동등성 시험이
이를 잡았다(`goat cube seed 0` 에서 `Some(...)` vs `None`). `sealed: usize`
필드(`slots.len()` at seal, `usize::MAX` while stale)를 두어 `clear`/`push` 가 무효화하고
`drain` 은 무효화하지 않도록 고쳤다.

## 측정

### 항목별 (계측 유지, 단일 실행)

| 항목 | 기준선 | Fenwick | 배율 |
|---|---:|---:|---:|
| `weighted_pick` ms | 682.9 | **161.7** | **4.23×** |
| `weighted_pick` ns/회 | 355 | 84 | 4.23× |
| `optimal_jump` ms | 687.3 | 684.3 | 1.00× (불변) |
| `acceptable_landing` ms | 161.1 | 160.5 | 1.00× (불변) |
| 경로 탐색 ms | 439.1 | 434.3 | 1.01× (불변) |
| 총 ms | 4 899.2 | 4 445.3 | 1.10× |

카운터는 **전부 동일**했다: `pick_candidate` 1 448, 루프 반복 1 925 840,
`acceptable_landing` 거부 1 752 080, `optimal_jump` 173 760 / `None` 23,
탐색 173 737 / 방문 노드 810 834. 상태 해시 `0541ff0ce96c0123` 동일.

`weighted_pick` 의 84 ns 에는 `Instant::now()` 2회 ≈ 40–50 ns 가 섞여 있다. 즉 실제
개선은 4.23× 보다 크지만, 계측기 비용을 뺀 값은 추정하지 않고 **측정된 4.23× 만** 보고한다.

### 틱 꼬리 (계측 유지, 단일 실행)

| 틱 | 기준선 ms | Fenwick ms |
|---|---:|---:|
| #3 | 295.09 | 223.07 |
| #4 | 93.91 | 72.86 |
| #5 | 92.94 | 73.41 |
| #6 | 90.48 | 71.17 |
| #9 | 92.28 | 73.23 |

`weighted_pick` 은 시작 폭주 구간(틱 #2–#17)에서만 활성이므로 p50 은 움직이지 않고
꼬리만 내려간다.

### ABBA 교대 측정 (계측 없음, 변형당 6회, 중앙값)

기준선은 **알고리즘만 다른 변이**로 만들었다(`JumpCandidates` 를 같은 API 뒤에서
`Vec` 스캔 + `remove` 로 구현). 시험·벤치마크 코드는 양쪽에 똑같이 들어 있다
(`worklog/13` 의 교훈: `git stash` 로 되돌리면 시험이 컴파일되지 않는다).

| 종류 | p50 기준선 | p50 개선 | p50 배율 | p99 기준선 | p99 개선 | p99 배율 | 상태 해시 |
|---|---:|---:|---:|---:|---:|---:|---|
| goat | 5.575 ms | 5.515 ms | 1.011× | 89.17 ms | **57.51 ms** | **1.551×** | 동일 |
| **cow (대조군)** | 2.890 ms | 2.915 ms | **0.991×** | 4.66 ms | 4.94 ms | **0.942×** | 동일 |

cow 는 `JumpCandidates` 를 전혀 쓰지 않으므로 이 변경이 영향을 줄 수 없다. 대조군이
개선 바이너리에 **불리한** 방향의 편향(p50 −0.9 %, p99 −5.8 %)을 보이므로, goat 의
p99 1.551× 는 **과장되지 않은 값**이다. (cow 의 p99 는 4.66 ms 로 goat 의 89 ms 와
전혀 다른 regime 이므로 이 편향으로 goat 수치를 보정하지는 않는다.)

### 정직한 한계 — p50 은 잡음 범위다

goat p50 은 1.011× 로 **측정 가능한 이득이 없다.** `weighted_pick` 은 틱 #2–#17 의
시작 폭주에서만 돌기 때문이다. 벤치마크는 염소 1 000마리를 같은 틱에 스폰하고
`LongJumpCooldownTicks` 가 0 에서 시작하므로 모두 동시에 후보를 소진한다.

실제 플레이에서 의미 있는 숫자는 **소진 1회당 비용**이다:

| | 기준선 | Fenwick |
|---|---:|---:|
| `weighted_pick` / `pick_candidate` 1회 | 0.472 ms | **0.112 ms** |

즉 **염소 롱점프 시도 1회당 0.36 ms 를 절약한다.** 쿨다운(600–1200틱)이 흩어지는 실제
서버에서는 이 절감이 p99 가 아니라 틱 시간의 완만한 감소로 나타난다. 그 경우의
엔드투엔드 효과는 **이 벤치마크로 측정하지 못했다.**

## 검증

- **동등성 시험 2개** (`brainy/tests.rs`):
  - `fenwick_picks_match_the_scan_and_remove` — 기준 구현(스캔 + `Vec::remove`)과
    Fenwick 구현의 **전체 소진 순서**를 비교. 실제 염소 큐브(1 330)·개구리 큐브(404)
    + n ∈ {0, 1, 2, 3, 7, 16, 64, 257, 1024} × 가중치 패턴 6종(전부 1 / 오름차순 /
    내림차순 / 난수 / 0 포함) × 시드 3종. 소진 후 `total <= 0` 출구까지 확인.
  - `fenwick_total_follows_the_remaining_weights` — 매 추첨마다 `total()` 이 남은
    가중치의 합과 같음을 확인.
- **변이 시험 2개**:
  - A — `find` 의 `<=` 를 `<` 로: `goat cube seed 0 step 16 roll 33150` 에서 실패.
  - B — `add(index, -weight)` 제거: `goat cube seed 0 step 2 roll 29838` 에서 실패.
- **5개 크레이트 전체 회귀**: game **560**(+2 신규) / net 30 / storage 73 /
  plugin-host 17 / world 18 — **실패 0**.

## 남은 문제

- **`optimal_jump` 687.3 ms (goat 의 14.0 %, 회당 3.95 µs)** 가 이제 가장 큰 단일 항목이다.
  `optimal_jump` 은 4개 각도(65/70/75/80)를 섞어 시도하지만 173 760회 중 `None` 은
  23회뿐이므로 **사실상 첫 각도에서 끝난다.** 비용은 `clear_transition` →
  `no_collision` → `block_boxes_for` 의 블록 읽기량(0.63×0.91×0.63 상자에 대해
  셀 + 고리 ≈ 30–40회, 각도당 4회 ≈ 140회)으로 보인다. **조기 종료 변형은 성공
  케이스(99.99 %)에서 이득이 없어** 채택 가치가 낮다. 블록 읽기 자체를 줄이려면
  경로 탐색의 `WorldCache` 같은 섹션 단위 캐시가 필요한데, 틱마다 위치가 달라
  재사용률이 낮을 가능성이 높다. **미측정.**
- `clear_transition` 이 매 호출 `Vec::new()` 스크래치를 새로 할당한다.
  `MobContext` 의 스크래치 버퍼로 옮기면 173 760회 할당이 사라지지만,
  mimalloc 기준 ~30 ns × 173 760 = 5.2 ms 로 `optimal_jump` 의 0.8 % 다. **미채택.**
- 개구리의 `not_preferred: Vec<(BlockPos, i32)>` 는 `remove(0)` 이라 O(n) memmove 다.
  `VecDeque` 로 바꾸면 같지만 개구리 시나리오를 측정하지 않았으므로 **미측정.**
- **`jump_candidates` 의 메모리**: 염소 1마리당 1 330 × 16 B = 21 KB + Fenwick 트리
  1 331 × 8 B = 10.6 KB. 1 000마리면 32 MB 다. `State` 가 `Clone` 이므로 복제 경로가
  있다면 비용이 든다. 이전 구현은 21 KB 였다. **+50 % 메모리**를 감수한 교환이다.
  롱점프 중이 아닌 염소는 `clear()` 로 비워 두므로 상시 점유가 아니라 **활성 구간에만**
  쓰인다.
- `worklog/14` 의 "틱 #38 일회성 설정 비용"은 이 실행에서 **틱 #39** 로 나왔고
  198–210 ms 였다. 여전히 원인 미확정.
- 센서 경로 스크래치 버퍼 재사용(`living_in` / `nearest_players` / `nearest_items`) —
  **미측정**, 예상 1–3 %.
- 플레이어 밀집 시나리오 엔드투엔드 측정 — **미측정**.
