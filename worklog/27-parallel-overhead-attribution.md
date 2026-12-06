# 27. 병렬 틱 단계의 오버헤드 귀속 — 배관이 아니라 파트 안의 중복 작업

날짜: 2026-12-07
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §6(핵심 시뮬레이션 아키텍처·멀티코어 확장성), §10(성능 검증), §7(전체 실행 경로)

---

## 0. 이 문서의 성격

`worklog/26` 은 "헬퍼 스레드를 늘려도 확정된 이득이 없다"는 사실과 함께, 그 원인을
**작업 입도가 너무 작고 대기 비용이 작업 자체보다 크다**고 추정했다(§3.2). 이 문서는 그 추정을
측정으로 검증하고 **대부분 틀렸음을 확인**한다.

새로 만든 것:

1. `crates/soulshale-test/tests/phase_overhead.rs` — 작업량을 고정하고 작업의 *성격*만 바꾸는
   마이크로 벤치마크.
2. `soulshale_server::scope_count()` — 프로세스 전역 스코프 카운터.
3. `soulshale_server::part_nanos()` / `timed_part()` — 병렬 파트 본문의 소요 시간을 **실행되는
   자리에서** 재는 카운터.
4. 프로파일러의 "Parallel parts by phase" 표 — 단계별 파트 시간과 벽 시간.
5. `ProcessSnapshot::capture_cpu()` — CPU 만 읽는 캡처.

`worklog/26` 의 추정 중 맞는 부분도 남는다: 대기·깨우기 비용은 실재하고, 커널 시간은 늘어난다.
다만 그것이 **주된** 원인은 아니다.

---

## 1. 실패한 실험 — 프로세스 CPU 카운터로는 단계별 CPU 를 잴 수 없다

`worklog/24` 의 `ProcessSnapshot` 은 Windows 에서 `GetProcessTimes` 를 읽는다. 이 값으로
단계별 CPU 시간을 귀속하는 표를 프로파일러에 넣으려 했고, 실제로 한 번 넣었다.

`cpu_counter_resolution` 진단(`phase_overhead.rs`)으로 카운터의 분해능을 쟀다. 바쁜 루프에서
관측한 증가분:

```
cpu counter: 61121 reads, 30 moved; steps in us: min 15625.0, median 15625.0, max 15625.0
```

**15.625 ms 단위로만 움직인다** — Windows 의 클럭 인터럽트 주기다. 한 틱의 한 단계는 0.01–1 ms
이므로, 두 읽기의 차이는 0 이거나 한 단위 통째로다. 455틱에 걸쳐 평균해도 단계당 오차는
대략 `15.625 ms / √455 ≈ 0.73 ms` 로, 측정 대상인 단계 시간보다 크다.

실제로 한 번 측정했을 때 "network in" 단계가 7헬퍼에서 5.46코어로 나왔는데, 이 값은 위 오차
범위 안이라 **의미가 없다**. 그래서:

- 그 표와 `cpuprobe` 모듈을 **철회했다**(코드에서 제거). 잘못된 숫자를 보고서에 남기지 않는다.
- 대신 `part_nanos` 를 만들었다. 파트 본문을 실행되는 스레드에서 `Instant` 로 재므로 분해능
  문제가 없다.

`ProcessSnapshot::capture_cpu()` 는 남겼다. `capture()` 가 메모리 카운터까지 읽는 것과 달리
CPU 만 읽어서 프로브로 쓸 수 있고, 위 분해능 진단이 그것을 사용한다.

### 1.1 남는 제약 — 틱당 CPU 의 정밀도

`Resources` 의 `cpu ms/tick` 은 틱마다 읽은 차이를 **합산**하므로 전체 구간에서 망원합이 되어
오차가 ±1단위(15.625 ms)다. 200틱 측정이면 ±0.078 ms/tick — 1.6 ms 틱의 5 % 다. 그래서 실제
출력에서 `kernel 0.000` / `kernel 0.078` 처럼 **정확히 0 또는 1단위**로만 나온다.
`cpu ms/tick` 의 총량은 쓸 수 있지만 `kernel`/`user` 분해와 "작업당 커널 시간" 같은 유도값은
정밀도가 0.078 ms/tick 보다 좋을 수 없다.

---

## 2. 마이크로 벤치마크 — 배관은 싸다

`phase_overhead.rs`: 스코프 하나에 `JOBS` 개의 작업을 넣고, **작업량은 고정**한 채 작업의 성격만
바꾼다. 기본값은 한 스코프에 48작업, 단일 스레드 기준 1500 µs 의 연산.

| variant | 각 작업이 하는 일 |
|---|---|
| `empty` | 아무것도 안 함 — 배관만 |
| `cpu` | 자기 스택에서만 연산, 공유 없음 |
| `alloc` | 같은 연산 + 자기 자신의 힙 할당 45회 |
| `arc` | 같은 연산 + 공유 `Arc` 복제 45회 |
| `mutex` | 같은 연산 + 공유 `Mutex` 짧은 점유 45회 |

`alloc`·`arc`·`mutex` 는 200플레이어 시나리오 한 틱의 모양(2 166 할당, 44–48 작업)에 맞춰
크기를 잡았다. 임의의 스트레스 시험이 아니라 그 모양의 공유 비용이다.

### 2.1 결과 (48작업, 1500 µs, 400 스코프)

| helpers | variant | wall µs | parts µs | wall 이득 | cpu 추가 |
|---:|---|---:|---:|---:|---:|
| 0 | empty | 10.66 | 2.35 | 1.00× | — |
| 0 | cpu | 1398.83 | 1389.39 | 1.00× | — |
| 0 | alloc | 1367.17 | 1359.26 | 1.00× | — |
| 0 | arc | 1273.06 | 1264.55 | 1.00× | — |
| 0 | mutex | 1537.15 | 1523.04 | 1.00× | — |
| 7 | empty | 29.83 | 1.57 | 0.36× | +156 µs |
| 7 | cpu | 307.45 | 1562.83 | **4.55×** | +352 µs |
| 7 | alloc | 258.51 | 1652.12 | 5.29× | +625 µs |
| 7 | arc | 290.69 | 1735.39 | 4.38× | +508 µs |
| 7 | mutex | 292.00 | 1905.18 | 5.26× | −117 µs |

읽을 수 있는 사실:

1. **배관(`empty`)은 스코프당 30 µs wall 이다.** 실제 틱은 8.5–9 스코프를 열므로 배관 전체가
   틱당 0.25 ms 남짓 — 1.6 ms 틱의 15 % 를 넘지 않는다. 게다가 실제 틱의 스코프는 작업 5개
   정도만 담으므로 스코프당 비용은 이보다 작다.
2. **순수 연산은 8스레드에서 4.55× 빨라진다.** 스레드 시간 합은 1389 → 1563 µs, 즉 +12 % 만
   늘어난다. **fork-join 기계 자체는 건강하다.**
3. **공유는 스레드 시간만 태운다.** `mutex` 는 +25 %, `arc` 는 +37 %, `alloc` 는 +19 % 의
   스레드 시간을 더 쓴다. 이 작업량(작업당 29 µs)에서는 벽 시간 이득이 유지된다.
4. `part_nanos` 교차 검증: 단일 스레드 `cpu` 에서 parts 1389 µs vs wall 1399 µs — 일치한다.

### 2.2 작업이 작으면 공유가 벽 시간까지 잡아먹는다

같은 도구로 `TARGET_US` 만 줄여 작업 크기를 실제 틱에 가깝게(작업당 3 µs) 만들었다.

| TARGET_US | variant | h0 wall | h7 wall | 이득 | h7 parts |
|---:|---|---:|---:|---:|---:|
| 250 | cpu | 258.22 | 77.00 | 3.35× | — |
| 250 | arc | 276.84 | 128.70 | 2.15× | — |
| 250 | mutex | 305.23 | 231.34 | **1.32×** | — |
| 150 | cpu | 154.30 | 56.83 | 2.72× | — |
| 150 | arc | 191.57 | 111.69 | 1.72× | — |
| 150 | mutex | 182.90 | 209.72 | **0.87×** | — |

`TARGET_US=150` + `mutex` 는 **벽 시간이 13 % 나빠지고** 스레드 시간은 +1055 µs 늘어난다. 실제
틱의 서명(벽 이득 없음 + 약 1.3 ms 의 추가 CPU)과 같은 모양이다. 다만 이 변형은 작업당 락 45회,
즉 스코프당 2 160회 획득이라는 인위적 강도다. 실제 틱에서 무엇이 이 역할을 하는지는 §3 에서
따로 측정했다.

---

## 3. 실제 틱 — 같은 작업이 스레드 시간 3.7–5.0배로 늘어난다

`part_nanos` 를 틱 경계에서 읽어 틱당 파트 시간을 얻었다(`scale_bench` 의 자원 줄).
`part_nanos` 는 인라인 파트(`Compute::parts` 의 `parts == 1` 경로, `for_each` 의 인라인 루프,
`FanOut` 의 `jobs == 1` 경로)도 동일하게 재므로, 헬퍼 0 과 7 의 값이 **같은 작업**을 가리킨다.
이 대칭을 빠뜨리면 헬퍼 0 의 값이 작게 나와 비교가 무효가 된다.

| 시나리오 | helpers 0 parts ms/tick | helpers 7 parts ms/tick | 배율 | 벽 시간 h0 → h7 |
|---|---:|---:|---:|---|
| 200p / 0m (1회) | 0.267 | 1.039 | 3.89× | 1.552 → 1.599 (+3.0 %) |
| 200p / 0m (2회) | 0.336 | 1.245 | 3.71× | 2.027 → 2.060 (+1.6 %) |
| 200p / 200m (1회) | 0.375 | 1.471 | 3.92× | 3.317 → 3.236 (−2.4 %) |
| 200p / 200m (2회) | 0.423 | 1.585 | 3.75× | 3.812 → 3.579 (−6.1 %) |
| 32p / 1000m (1회) | 0.064 | 0.321 | 5.02× | 5.710 → 5.791 (+1.4 %) |
| 32p / 1000m (2회) | 0.063 | 0.320 | 5.08× | 5.641 → 5.619 (−0.4 %) |

**같은 작업을 8스레드에 나눠 주면 스레드 시간 합이 3.7–5.0배가 되고, 틱의 벽 시간은 변하지
않는다.** 이 기계의 산포(같은 구성 2.95–4.99 ms) 안에서 벽 시간 차이는 확정할 수 없다.

틱당 스코프·작업 수도 같은 실행에서 얻었다.

| 시나리오 | 스코프/틱 | 긴급 작업/틱 | 틱 스레드 직접 실행/틱 | 헬퍼 대기/틱 |
|---|---:|---:|---:|---:|
| 200p / 0m | 8.5 | 44.0 | 18.8 | 37.2 |
| 200p / 200m | 9.0 | 48.0 | 27.1 | 35.0 |
| 32p / 1000m | 6.0 | 16.0 | 9.5 | 14.3 |

---

## 4. 어느 단계가 팽창하는가 — 프로파일러의 "Parallel parts by phase"

200p / 200m, 보정된 싱크, 1초 프로파일.

| 단계 | parts h0 | parts h7 | 배율 | wall h0 | wall h7 |
|---|---:|---:|---:|---:|---:|
| entity tracking | 0.093 | 0.581 | **6.2×** | 0.609 | 0.503 |
| network out (flush) | 0.249 | 0.323 | 1.3× | 0.434 | 0.350 |
| network in (packets) | 0 (실행 안 함) | 0.277 | — | 0.255 | 0.253 |
| player ticks | 0 | 0.162 | — | 0.568 | 0.587 |
| chunk sending | 0 | 0.007 | — | 0.004 | 0.028 |
| **합계** | **0.342** | **1.350** | **3.9×** | | |

### 4.1 entity tracking 6.2배 — `deliver` 가 파트마다 전체 격자 질의를 되풀이한다

`crates/soulshale-server/src/survival/deliver.rs:197-275` 의 파트 본문은 **모든** `reaches` 를
순회하고, 각 reach 마다 `near_rows(grid, receivers.len(), pos, range, &mut near)` 로 격자 질의를
한 뒤, 자기 파트 범위의 row 만 남긴다:

```rust
for &(reach, start, end) in reaches {          // 모든 reach — 파트마다
    match reach {
        Reach::Tracking { pos, .. } => {
            near_rows(grid, receivers.len(), pos, player_range, &mut near);  // 파트마다 다시
            for &row in &near {
                if !rows.contains(&(row as usize)) { continue; }             // 자기 범위만
                ...
                add(row, frame);
            }
        }
```

`near_rows` 는 공간 질의이고 `reaches` 의 길이는 추적 대상 엔티티 수에 비례한다. 파트가 8개면
이 질의가 8번 돈다. **파티셔닝이 끝나는 부분(`add`, 즉 `extend_from_slice`)만 실제로 나뉘고,
그 앞의 질의는 나눠지지 않는다.** 이것이 6.2배의 정체다.

대조: `waypoints.rs:723` 의 파트는 자기 `part` 만 순회한다 — 중복이 없다. `FanOut`
(`players.rs:246-325`)도 `runs` 를 범위로 나눠 각 파트가 자기 `runs` 만 처리하고, 뷰어별 버퍼를
파트마다 따로 둔 뒤 `send` 단계에서 순서대로 병합한다 — 중복이 없고 순서도 보존된다.

`deliver` 를 `FanOut` 식으로 바꾸면(파트별로 reach 를 나누고, 뷰어별 버퍼를 파트마다 두고, 마지막에
순서대로 병합) 질의 중복이 사라진다. **이것이 다음 작업이다(§7).**

### 4.1.1 정정 — 이 귀속은 틀렸다 (후속 작업에서 확인)

위 §4.1 은 **코드만 읽고 쓴 것이고, 측정으로 확인하지 않았다.** 이어진 작업에서 두 가지 사실이
확인되어 이 귀속은 폐기한다.

1. **`deliver_parts` 는 이 문서의 모든 측정에서 한 번도 실행되지 않았다.**
   `survival.rs:161` 의 `PARALLEL_RECEIVERS = 256` 이고, `deliver` 의 병렬 분기는
   `self.receivers.len() >= PARALLEL_RECEIVERS` 를 요구한다(`deliver.rs:63`).
   `self.receivers` 는 `build_grid` 가 플레이어마다 하나씩 채우므로 길이가 곧 플레이어 수다.
   이 문서의 시나리오는 200p / 0m, 200p / 200m, 32p / 1000m 으로 **모두 256 미만**이다.
   따라서 `run_parts` 의 중복 질의는 이 문서의 어떤 수치에도 들어 있지 않다.

2. **`deliver` 는 `entity tracking` 단계가 아니라 `entities` 단계에서 호출된다.**
   `deliver` 의 호출 지점은 `mobs.rs`(229, 340, 512, 1137, 1151, 1175, 1403, 1560),
   `survival.rs`(630, 842), `world/travel.rs:472`, `mobs/bosses.rs:25` 뿐이고 모두
   `lap!(self, Entities)` 구간 안이다. `lap!(self, Tracking)` 구간(`world.rs:1160-1174`)은
   `track_entities` + `send_entity_updates` + `send_dirty_attributes` 뿐이다.

즉 §4 의 표에서 `entity tracking` 의 6.2배는 `deliver` 와 무관하고, 원인은 `track_entities`
(트래커의 `map_parts`) 또는 `FanOut` 에 있다. **이 문서의 "근본 원인" 결론은 철회한다.**
중복 질의 자체는 코드로 확인된 사실이지만(§4.1 의 코드 인용은 정확하다), **256명 이상의 시나리오에서만
발현되며 그 시나리오에서는 아직 측정하지 않았다.**

### 4.1.2 정정 — `part_nanos` 의 대칭이 두 곳에서 깨져 있었다

§3 은 "`part_nanos` 는 인라인 파트도 대칭으로 잰다"고 적었고, `Compute::parts`·`parts_zip`·`for_each`·
`FanOut` 에 대해 그것을 맞췄다. **그러나 `Compute` 를 거치지 않는 인라인 분기가 두 곳 더 있었다.**

| 위치 | 우회 |
|---|---|
| `soulshale-world/src/tracking/chunk.rs:736` `map_parts` | `parts == 1` 이면 `job(items, out)` 를 직접 호출하고 `input.fork` 를 부르지 않는다 |
| `soulshale-game/src/level/tiles.rs:169` `Phases::map` | `parts == 1` 이면 `job(items, &mut out)` 를 직접 호출하고 `self.fork` 를 부르지 않는다 |

트래커의 가시성 검사(`map_parts`)는 `phase_threads == 1` 일 때 정확히 이 분기를 탄다. 따라서
**헬퍼 0 의 `entity tracking` parts 0.093 ms 는 트래커의 일을 통째로 빠뜨린 값**이었고,
헬퍼 7 의 0.581 ms 는 그 일을 포함한다. 6.2배라는 배율 자체가 **측정 결함**이었다.

두 곳 모두 `parts == 1` 일 때도 `fork` 를 거치도록 고쳤다. `fork` 의 클로저는 `Sync` 여야 하는데
`&mut Vec<R>` 는 `R: Send` 만으로는 `Sync` 가 아니므로, 할당 없이 `Mutex` 로 감싼다
(틱당 최대 5회, 경합 없음). 수정 후의 수치는 `worklog/30` 에 있다.

### 4.2 network in — 헬퍼에서만 하는 작업이 있다

`collide_ahead`(`players/joining.rs:717-745`)는 `works_ahead(compute, players.len())` 가 참일
때만 실행된다. 헬퍼 0 에서는 `phase_threads == 1` 이라 거짓이고, `moves_ahead` 를 비운다.
즉 **헬퍼 7 은 헬퍼 0 이 아예 하지 않는 일을 0.277 ms/tick 의 스레드 시간으로 한다.**
그만큼 직렬 작업이 줄어들어야 벽 시간이 이득을 보는데, network in 의 벽 시간은 0.255 → 0.253 으로
그대로다. 이 작업이 실제로 직렬 비용을 대체하고 있는지, 아니면 순수한 추가 작업인지 아직
확인하지 못했다(§7).

### 4.3 player ticks 0.162 ms — 확인하지 못한 파트

`player ticks` 에 0.162 ms/tick 의 파트가 있다. `progress.rs:311`·`waypoints.rs:723`·
`survival.rs:84` 중 어느 것인지 이 턴에는 호출 지점별로 쪼개지 않았다.

---

## 5. `worklog/26` 정정

| `worklog/26` 의 진술 | 측정 결과 |
|---|---|
| §3.2 "작업 입도가 너무 작고, 대기 비용이 작업 자체보다 크다"가 이득 없음의 주된 원인 | **대부분 틀림.** 배관은 스코프당 30 µs 이고 틱당 8.5–9 스코프다. 순수 연산은 8스레드에서 4.55× 빨라진다. 원인은 **파트 안의 중복 작업(§4.1)과 공유 상태**다. |
| §3.1-2 "작업당 약 18 µs 의 커널 시간" | 커널 시간 자체가 15.625 ms 단위로만 읽힌다(§1.1). 유도값의 정밀도는 ±0.078 ms/tick 이하다. |
| §3.1-4 "작업당 약 34 µs 의 CPU 오버헤드" | 같은 이유. 다만 총량(+1.2–1.6 ms/tick)은 유효하다. |
| §2.4 "`worklog/17` 의 −15.4 % 는 하네스 복사가 병렬화된 것" | 유효. |
| §1.1 비용 분해, §2 헬퍼 스윕 | 유효. |

`worklog/26` §3.2 의 개선 방향 1(작업 수를 줄인다)은 **근거가 없어졌다**. 방향 2(대기 방식)는
여전히 타당하지만 최대 회수량이 배관 전체(틱의 15 % 이하)라 우선순위가 낮다.

---

## 6. 계측 코드가 프로덕션에 남는 비용

`timed`/`timed_part` 는 파트마다 `Instant::now()` 두 번과 원자적 가산 한 번을 한다.
`phase_overhead` 의 `empty` 변형에서 헬퍼 0 스코프가 4.72 µs → 10.66 µs 로 늘었으므로
작업당 약 0.12 µs 다. 틱당 45 파트면 5.4 µs — 1.6 ms 틱의 0.34 % 다. 이 기계의 측정 산포
(15 %) 아래라 직접 측정은 할 수 없고, 연산 수에서 유도한 값이다.

---

## 7. 회귀 검증

| 검사 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | EXIT 0 |
| `cargo test -p soulshale-test --lib --no-fail-fast` | 10 passed |
| `cargo test -p soulshale-server --lib` | 120 passed |
| `cargo test -p soulshale-test --test parity -- fast_scenarios` | **4/5 회 통과, 1회 실패** |

### 7.1 미해결 — parity 간헐 실패 1회

parity Fast 545개를 5회 돌렸더니 **1회가 exit 101 로 실패했다.** 실패한 실행의 출력은
`Select-Object -Last 25` 로 잘려서 **패닉 메시지를 확보하지 못했다.** 이후 3회 연속 재실행은 모두
통과했다(129.65 s, 그리고 3회 모두 exit 0). 즉 **재현되지 않았다.**

이 변경은 계측 코드뿐이다 — 파트 본문을 `Instant::now()` 두 번과 원자적 가산 한 번으로 감쌌고,
시뮬레이션 의미를 바꿀 수 있는 지점은 없다. 따라서 이 실패는 (a) 이전부터 있던 타이밍 민감 시나리오가
계측의 미세한 타이밍 변화로 드러났거나, (b) 이 변경과 무관한 기존 간헐 실패일 가능성이 있다.
**둘 중 어느 쪽인지 확인하지 못했다.**

**미해결 문제로 남긴다.** 다음에 parity 가 실패하면 반드시 전체 출력을 파일로 남기고
`panicked`/`assertion` 줄과 시나리오 이름을 확보할 것. 재현 시도가 우선이며, 재현되지 않는다고
해서 "문제없음"으로 처리하지 않는다.

---

## 8. 남은 문제

1. **`deliver` 의 중복 질의 제거**(§4.1). `FanOut` 식으로 파트별 버퍼 + 순서 병합. 패킷 순서
   보존을 parity 로 확인해야 한다. 예상 효과: entity tracking 파트 0.581 → 0.1 ms 근처.
2. **`collide_ahead` 의 작업량 동등성**(§4.2). 헬퍼 7 이 하는 0.277 ms 가 직렬 작업을 대체하는지
   확인. 대체한다면 헬퍼 0 경로에도 같은 계산을 넣어 비교가 공정해져야 한다.
3. **`player ticks` 의 0.162 ms 파트 출처**(§4.3). 호출 지점별 계측.
4. **프로덕션 `ComputePool` 에 같은 카운터.** 지금은 하네스의 `PhaseThreads` 만 쟀다.
5. **틱 단계 배분(벽 시간)의 200p/200m 기준선**은 §4 에 있지만, 200p/0m 은 `worklog/26` §5-1
   이후 이 문서에서 한 번 더 측정했다(§3).
6. `scale_bench` 의 네트워크 사각지대(`network(false)`), Bulk 티어 parity 126개, 릴리스
   파이프라인, 원격 벤치마크 서버는 그대로 남아 있다.
7. **parity 간헐 실패 1회(§7.1)** — 패닉 메시지 미확보, 재현 안 됨.

---

## 9. 재현 명령

```powershell
$env:CARGO_TARGET_DIR='C:\soulshale-target'
$env:SOULSHALE_NO_AUTO_CLEAN='1'
$plain='C:\soulshale-target\release-fast\deps\scale_bench-<hash>.exe'
$over='C:\soulshale-target\release-fast\deps\phase_overhead-<hash>.exe'

# CPU 카운터 분해능 (15.625 ms 단위)
& $over --ignored --nocapture --exact cpu_counter_resolution

# 작업 성격별 마이크로 벤치마크
& $over --ignored --nocapture --exact phase_overhead
$env:TARGET_US='150'; & $over --ignored --nocapture --exact phase_overhead

# 틱당 파트 시간·스코프·작업 수 (벽 시간 비교는 이쪽)
$env:TICKS='200'; $env:WARMUP='20'; $env:SOULSHALE_BENCH_SPLIT_BATCHES=''
$env:HELPERS='0,7'; $env:PLAYERS='200'; $env:MOBS='200'
& $plain --ignored --nocapture --exact scale_bench_sweep

# 단계별 파트 시간
$env:PLAYERS='200'; $env:MOBS='200'; $env:HELPERS='7'
& $plain --ignored --nocapture --exact scale_bench_phases
```
