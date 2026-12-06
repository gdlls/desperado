# worklog/30 — 병렬 귀속의 정정과 "미리 계산" 경로의 A/B

날짜: 2026-12-07
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §6(핵심 시뮬레이션 아키텍처·멀티코어 확장성), §10(성능 검증), §7(전체 실행 경로)
이전 문서: `worklog/26`(보정된 기준선), `worklog/27`(병렬 오버헤드 귀속), `worklog/28`(§4 조사), `worklog/29`(§5 조사)

---

## 0. 이 문서의 성격

`worklog/27` 은 "헬퍼 7 에서 틱당 파트 시간이 3.9배로 늘어난다"는 측정에서 출발해, 그 원인이
`deliver.rs` 의 중복 격자 질의라고 결론지었다(§4.1). 이 문서는 그 결론이 **틀렸음**을 확인하고,
계측 자체의 결함 2건을 고친 뒤 다시 잰 결과를 기록한다.

요약:

1. `deliver_parts` 는 `worklog/26`·`27` 의 어떤 시나리오에서도 **실행되지 않았다.** 따라서 §4.1 의
   "근본 원인"은 근거가 없다.
2. `part_nanos` 의 인라인 대칭이 **두 곳 더** 깨져 있었다. 고치자 헬퍼 0 의 파트 시간이
   0.375 → 0.734 ms/tick 로 두 배가 되었고, 전체 배율은 3.9× → **1.88×** 로 줄었다.
3. `FanOut` 의 `jobs` 는 이 벤치마크의 모든 시나리오에서 **1** 이다. "뷰어마다 `send_batch` 가
   jobs 배로 늘어난다"는 가설은 **기각**된다.
4. "미리 계산"(ahead) 경로 세 개를 끄면 파트 시간은 24~38 % 줄지만 **벽 시간은 시나리오마다
   부호가 다르다**(−5.0 %, +2.7 %, +1.8 %, +4.0 %). 기본값을 바꾸지 않는다.

---

## 1. `worklog/27` 정정

### 1.1 `deliver_parts` 는 실행되지 않았다

`survival.rs:161` `PARALLEL_RECEIVERS = 256`, `survival.rs:164` `PARALLEL_PAIRS = 128 * 1024`.
`deliver.rs:61-65` 의 병렬 분기 조건:

```rust
c.phase_threads() > 1
    && self.receivers.len() >= PARALLEL_RECEIVERS
    && effects.len().saturating_mul(self.receivers.len()) >= PARALLEL_PAIRS
```

`self.receivers` 는 `build_grid` 가 플레이어마다 하나씩 채우므로 길이가 곧 플레이어 수다.

| 시나리오 | receivers | 조건 1 | 조건 2 |
|---|---:|---|---|
| 200p / 0m | 200 | 200 < 256 → **실패** | — |
| 200p / 200m | 200 | 200 < 256 → **실패** | — |
| 32p / 1000m | 32 | **실패** | — |
| 300p / 200m | 300 | 통과 | `effects.len() >= 437` 필요 |

300p 에서 조건 2 가 실패하는 것은 **측정으로 확인**했다. 프로파일러의 "Parallel parts by phase" 에
`overworld: entities` 행이 200p·300p 모두에서 **없다**(`deliver_parts` 는 `lap!(self, Entities)`
구간에서 도므로, 돌았다면 행이 생긴다). 즉 이 벤치마크는 틱당 437개 미만의 효과만 만든다.

**결론**: `deliver.rs` 의 중복 질의는 코드로 확인된 사실이지만, 이 문서까지의 어떤 수치에도 들어 있지
않다. 이 최적화는 **아직 측정할 수 없는 상태**이며, 측정 경로를 먼저 확보해야 한다(§8).

### 1.2 `part_nanos` 의 대칭이 두 곳에서 더 깨져 있었다

`worklog/27` §3 은 인라인 파트도 대칭으로 잰다고 적었고 `Compute::parts`·`parts_zip`·`for_each`·
`FanOut` 에 대해 맞췄다. 그러나 `Compute` 를 거치지 않는 인라인 분기가 두 곳 더 있었다.

| 위치 | 우회 |
|---|---|
| `soulshale-world/src/tracking/chunk.rs:736` `map_parts` | `parts == 1` 이면 `input.fork` 를 부르지 않고 `job(items, out)` 직접 호출 |
| `soulshale-game/src/level/tiles.rs:169` `Phases::map` | `parts == 1` 이면 `self.fork` 를 부르지 않고 `job(items, &mut out)` 직접 호출 |

트래커의 가시성 검사(`map_parts`)는 `phase_threads == 1` 일 때 정확히 이 분기를 탄다. 그래서
헬퍼 0 의 `entity tracking` 파트 0.093 ms 는 **트래커의 일을 통째로 빠뜨린 값**이었고,
헬퍼 7 의 0.581 ms 는 그 일을 포함했다. **6.2배라는 배율 자체가 측정 결함이었다.**

수정: 두 곳 모두 `parts == 1` 일 때도 `fork` 를 거친다. `fork` 의 클로저는 `Sync` 여야 하는데
`&mut Vec<R>` 는 `R: Send` 만으로는 `Sync` 가 아니므로, 할당 없이 `Mutex` 로 감싼다.
틱당 최대 5회 호출되고 경합이 없다.

```rust
// soulshale-world/src/tracking/chunk.rs
if parts == 1 {
    let slot = Mutex::new(out);
    (input.fork)(1, &|_| {
        let mut out = slot.lock().unwrap_or_else(PoisonError::into_inner);
        job(items, &mut out);
    });
    return;
}
```

---

## 2. 보정된 계측 — 틱 전체

`scale_bench_sweep`, `TICKS=200`, `WARMUP=20`, `SOULSHALE_BENCH_SPLIT_BATCHES=''`.
`part_nanos` 대칭 수정 **후**의 값.

### 2.1 200p / 200m

| | helpers 0 | helpers 7 |
|---|---:|---:|
| mean | 2.941 ms | 2.953 ms |
| p50 / p95 / p99 / max | 2.679 / 4.274 / 5.126 / 10.542 | 2.809 / 3.760 / 5.077 / 10.924 |
| cpu | 3.125 ms/tick (kernel 0.156) | 4.141 ms/tick (kernel 0.859) |
| cores | 1.06 | 1.40 |
| scopes / tick | 0.0 | 9.0 |
| urgent jobs / helped / helper waits | 0 / 0 / 0 | 48.0 / 28.8 / 33.1 |
| **parts** | **0.734 ms/tick** | **1.371 ms/tick** |
| state | `4072363763513fbe` | `4072363763513fbe` |

`worklog/27` §3 의 같은 조건 값은 0.375 / 1.471 ms/tick 이었다. **헬퍼 0 이 0.375 → 0.734 로
두 배가 되었다** — 대칭 수정으로 트래커와 타일 틱의 인라인 작업이 비로소 계측에 들어온 것이다.
전체 배율은 3.9× → **1.87×**.

### 2.2 300p / 200m

| | helpers 0 | helpers 7 |
|---|---:|---:|
| mean | 3.946 ms | 3.678 ms |
| p50 / p95 / p99 / max | 3.647 / 5.594 / 7.047 / 8.169 | 3.602 / 4.635 / 5.248 / 5.470 |
| cpu | 3.750 ms/tick | 5.078 ms/tick |
| cores | 0.95 | 1.38 |
| scopes / tick | 0.0 | 9.0 |
| urgent jobs / helped / helper waits | 0 / 0 / 0 | 55.0 / 26.2 / 44.6 |
| **parts** | **1.103 ms/tick** | **2.409 ms/tick** |
| state | `85d7b1405b80c8f6` | `85d7b1405b80c8f6` |

300p 의 −6.8 % 는 **단일 실행**이다. 이 기계의 산포(같은 구성 200p/200m 가 2.95~4.99 ms) 안이라
확정하지 않는다. 파트 배율은 2.18×.

---

## 3. 보정된 계측 — 단계별

`scale_bench_phases`(서버 자체 프로파일러). 프로파일러가 자체 비용을 더하므로 **벽 시간은
`scale_bench_sweep` 과 비교할 수 없다.** 단계 안에서의 h0↔h7 비교만 쓴다.
값은 `parts ms/tick / wall ms/tick`.

### 3.1 200p / 200m, 헬퍼 0·1·2·4·7

| 단계 | h0 | h1 | h2 | h4 | h7 |
|---|---:|---:|---:|---:|---:|
| entity tracking | 0.475 / 0.586 | 0.549 / 0.519 | 0.548 / 0.488 | 0.607 / 0.537 | 0.580 / 0.506 |
| network out (flush) | 0.226 / 0.394 | 0.268 / 0.372 | 0.283 / 0.342 | 0.322 / 0.381 | 0.316 / 0.348 |
| network in (packets) | **0** / 0.241 | 0.174 / 0.278 | 0.179 / 0.258 | 0.236 / 0.279 | 0.271 / 0.257 |
| player ticks | **0** / 0.512 | 0.117 / 0.577 | 0.101 / 0.543 | 0.135 / 0.588 | 0.161 / 0.577 |
| mob spawning | 0.026 / 0.044 | 0.030 / 0.051 | 0.027 / 0.048 | 0.031 / 0.053 | 0.029 / 0.050 |
| chunk sending | 0 / 0.003 | — | — | — | 0.006 / 0.022 |
| random ticks | 0 / 0.008 | — | — | — | 0.003 / 0.011 |
| **parts 합계** | **0.727** | **1.138** | **1.138** | **1.331** | **1.366** |

`worklog/27` §4 의 표(대칭 수정 전)와 비교하면:

| 단계 | `worklog/27` 배율 | 이 문서의 배율 |
|---|---:|---:|
| entity tracking | 6.2× | **1.22×** |
| network out | 1.3× | 1.40× |
| 전체 | 3.9× | **1.88×** |

### 3.2 300p / 200m

| 단계 | h0 | h7 |
|---|---:|---:|
| entity tracking | 0.648 / 0.775 | 1.051 / 0.583 |
| network out | 0.379 / 0.626 | 0.583 / 0.543 |
| network in | 0 / 0.363 | 0.425 / 0.349 |
| player ticks | 0 / 0.735 | 0.230 / 0.831 |
| mob spawning | 0.039 / 0.065 | 0.038 / 0.067 |
| chunk sending | 0 / 0.006 | 0.013 / 0.039 |
| random ticks | 0 / 0.013 | 0.003 / 0.016 |
| **parts 합계** | **1.066** | **2.343** |

---

## 4. 어느 코드가 어느 단계인가

`lap!` 경계(`world.rs`)와 호출 지점을 읽어 각 단계의 병렬 파트를 확정했다.

| 단계 | 병렬 파트 | 헬퍼 0 에서 |
|---|---|---|
| entity tracking | 트래커 `map_parts`(`tracking/chunk.rs:535`, `:666`) + `FanOut` fill/send(`players.rs`) | 둘 다 인라인(계측됨) |
| network out | `progress::tick` 의 발전 과제 검사(`progress.rs:311`) + waypoints 쌍 갱신(`waypoints.rs:723`) | 둘 다 인라인(계측됨) |
| network in | `collide_ahead`(`players/joining.rs:734`) | **`works_ahead` 게이트로 실행 안 함** |
| player ticks | `players_inside_blocks`(`world.rs:1397`) + `inside_ahead`(`survival.rs:84`) | **`works_ahead` 게이트로 실행 안 함** |
| mob spawning | `Phases::map`(`natural.rs:428`, `:560`) | 인라인(계측됨) |

따라서 `player ticks` 의 0.117~0.161 ms 는 `progress::tick` 이 **아니다**. `progress::tick` 은
`tick_connections` 안에서 `lap!(PlayerTicks)`(1232) ~ `lap!(NetworkOut)`(1256) 사이에 있으므로
`network out` 행에 들어간다. `player ticks` 의 파트는 오직 `works_ahead` 로 게이트된 두
"미리 계산" 패스뿐이고, 그래서 헬퍼 0 에서 정확히 0 이다.

### 4.1 헬퍼 7 의 추가 스레드 시간 +0.639 ms/tick 의 구성 (200p/200m)

| 출처 | 증가량 | 성격 | 벽 시간 |
|---|---:|---|---|
| network in (`collide_ahead`) | +0.271 | 헬퍼에서만 하는 작업 | 0.241 → 0.257 (**+7 %**) |
| player ticks (`players_inside_blocks` + `inside_ahead`) | +0.161 | 헬퍼에서만 하는 작업 | 0.512 → 0.577 (**+13 %**) |
| entity tracking | +0.105 | 같은 작업의 팽창 | 0.586 → 0.506 (−14 %) |
| network out | +0.090 | 같은 작업의 팽창 | 0.394 → 0.348 (−12 %) |
| mob spawning 외 | +0.012 | — | 0.044 → 0.050 |
| **합계** | **+0.639** | | |

**추가 스레드 시간의 68 % 가 헬퍼에서만 존재하는 작업이고, 그 두 단계는 둘 다 벽 시간이
느려진다.** 반대로 실제 이득을 내는 두 단계(entity tracking −14 %, network out −12 %)의
팽창은 합쳐 +0.195 ms/tick 에 불과하다.

이 패턴은 헬퍼 1·2·4 에서도 같다. `player ticks` 벽 시간은 h0 0.512 대비 h1 0.577, h2 0.543,
h4 0.588, h7 0.577 — **네 번 모두 느리다.** `network in` 은 0.241 대비 0.278, 0.258, 0.279,
0.257 — 한 번도 빨라지지 않는다.

---

## 5. `FanOut` 가설의 검증과 기각

`worklog/27` 은 `FanOut` 에 중복이 없다고 적었다. 이 문서는 다른 가설을 세우고 검증했다:
`jobs > 1` 이면 뷰어마다 배치 버퍼가 `jobs` 개 생기므로 **할당과 `send_batch` 호출이 jobs 배로
늘어난다**는 것.

검증 방법: `FanOut` 의 두 단계(fill / send)를 `part_nanos` 와 별도로 계측하는
`fan_out_stats()`(`players.rs`)를 추가하고 `scale_bench` 가 한 줄로 출력하게 했다.

| 시나리오 | helpers | fill | send | send_batch/tick |
|---|---:|---|---|---:|
| 200p/200m | 0 | 0.090 ms / 1.1 parts / 135.3 KiB | 0.009 ms / 1.1 parts | 158.9 |
| 200p/200m | 7 | 0.097 ms / 1.1 parts / 135.3 KiB | 0.011 ms / 4.4 parts | 158.9 |
| 300p/200m | 0 | 0.126 ms / 1.1 parts / 184.4 KiB | 0.014 ms / 1.1 parts | 213.9 |
| 300p/200m | 7 | 0.128 ms / 1.1 parts / 184.4 KiB | 0.023 ms / 5.5 parts | 213.9 |

**가설은 기각된다.**

1. `jobs` 는 네 경우 모두 **1** 이다. `jobs = workers.min(pairs.div_ceil(FAN_OUT_PAIRS_PER_JOB))`
   이고 `FAN_OUT_PAIRS_PER_JOB = 65 536` 인데, 이 시나리오들의 `pairs` 가 그보다 작다.
   따라서 fill 은 **병렬화되지 않는다**(1.1 parts).
2. `send_batch` 호출 수는 h0 과 h7 에서 **같다**(158.9, 213.9). jobs 가 1 이므로 늘지 않는다.
3. 늘어난 것은 send 의 **파트 수**(1.1 → 4.4, 1.1 → 5.5)뿐이고, 파트 시간은 0.009 → 0.011,
   0.014 → 0.023 ms 로 미미하다.
4. fill 이 1.1 parts 라는 것은 `entity tracking` 의 병렬 이득이 `FanOut` 이 아니라
   **트래커의 `map_parts`** 에서 나온다는 뜻이다.

`jobs > 1` 인 경우(`pairs >= 65 537`)는 이 벤치마크로 도달하지 못해 **측정하지 못했다.**
`jobs > 1` 에서 할당·`send_batch` 가 jobs 배가 되는 것은 코드 구조상 사실이지만, 그때 벽 시간이
어떻게 되는지는 모른다. 이 문서는 그 경우를 판단하지 않는다.

`SOULSHALE_FANOUT_JOBS` / `SOULSHALE_FANOUT_SEND_JOBS` 실험 오버라이드는 결과가 쓰이지 않아
**제거했다.** `fan_out_stats()` 는 남겼다(측정 경로).

---

## 6. "미리 계산" 경로 A/B

§4.1 의 결론("미리 계산 패스가 순수한 추가 비용")을 직접 확인하기 위해
`works_ahead`(`players.rs:65`)에 측정용 오버라이드 `SOULSHALE_AHEAD_MIN_PLAYERS` 를 넣고
A(기본, 켜짐) / B(`100000`, 꺼짐)을 **ABBA 순서로 교대** 실행했다. 헬퍼 7 고정.

`works_ahead` 가 꺼지면 `collide_ahead`, `players_inside_blocks`, `inside_ahead` 세 패스가
모두 빠진다.

### 6.1 결과

| 시나리오 | A mean (ms) | B mean (ms) | B/A 벽 | A parts | B parts | B/A parts |
|---|---:|---:|---:|---:|---:|---:|
| 200p/200m (2라운드) | 3.469 | 3.295 | **0.950** | 1.543 | 1.047 | 0.679 |
| 200p/0m | 1.671 | 1.716 | **1.027** | 1.053 | 0.651 | 0.618 |
| 32p/1000m | 5.110 | 5.203 | **1.018** | 0.318 | 0.243 | 0.764 |
| 300p/200m | 4.198 | 4.366 | **1.040** | 2.528 | 1.860 | 0.736 |

원자료(200p/200m, ABBA 2라운드):

| 순서 | A | B | B | A |
|---|---:|---:|---:|---:|
| 1라운드 | 3.014 | 2.845 | 3.065 | 2.989 |
| 2라운드 | 3.861 | 3.654 | 3.614 | 4.010 |

2라운드는 기계 전체가 느려졌다(3.0 → 3.9 ms). 그래서 실행 간 비교는 무의미하고 인접 쌍만 본다.
200p/200m 의 인접 4쌍은 모두 B 가 우세지만, 나머지 세 시나리오는 A 가 우세다.

부수 효과(전부 B 에서 감소): 스코프 8.5~9.0 → 5.5~6.0 / tick, urgent jobs 44~55 → 23~34 / tick,
helper waits 30~47 → 16~29 / tick. 상태 해시는 8회 모두 동일.

### 6.2 판정

- **파트 시간은 네 시나리오 모두에서 24~38 % 감소한다.** 미리 계산 패스가 0.25~0.67 ms/tick 의
  스레드 시간을 쓴다는 것은 확정이다.
- **벽 시간은 부호가 시나리오마다 다르다**(−5.0 %, +2.7 %, +1.8 %, +4.0 %). 네 값 모두 이 기계의
  산포(15 %) 안이다.
- 따라서 "미리 계산 패스는 손해"도 "이득"도 **확정할 수 없다.** 한 워크로드(200p/200m)의 결과로
  `AHEAD_MIN_PLAYERS` 를 바꾸는 것은 벤치마크 맞춤이므로 **기본값을 바꾸지 않는다.**

### 6.3 남는 의문

`collide_ahead` 의 문서(`players/joining.rs:709-716`)는 "블록이 바뀌지 않은 동안은 답을 가져가고
그렇지 않으면 새로 충돌 계산한다"고 한다. 그런데 §3.1 에서 `network in` 의 벽 시간은 헬퍼를
켜도 한 번도 줄지 않는다. 두 가능성 중 어느 쪽인지 확인하지 못했다.

1. 답이 거의 다 폐기되어 직렬 충돌 계산이 그대로 남는다(그러면 미리 계산이 순수한 추가 비용).
2. 답은 쓰이지만 `network in` 단계의 나머지 직렬 작업(패킷 처리·검증)이 워낙 커서 묻힌다.

이를 가리려면 `MovesAhead::answer` 가 맞은 횟수와 폐기된 횟수를 세는 계측이 필요하다.
**이것이 다음 작업이다(§8).**

---

## 7. 회귀 검증

| 검사 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | **EXIT 0** |
| `cargo test -p soulshale-test --lib --no-fail-fast` | **10 passed, 0 failed** |
| `cargo test -p soulshale-server --lib` | **120 passed, 0 failed** |
| `cargo test -p soulshale-test --profile release-fast --test parity --no-run` | **EXIT 0** |
| `parity --nocapture fast_scenarios` (545개) | **2회 모두 통과** (127.54 s, 129.92 s) |
| `scale_bench_sweep` 상태 해시 | h0 = h7 (200p/200m `4072363763513fbe`, 300p/200m `85d7b1405b80c8f6`, 200p/0m `f2bda1f65fc687d9`, 32p/1000m `f4809ddcdc6dec65`) |
| A/B 16회 상태 해시 | 전부 동일 |

`map_parts`·`Phases::map` 의 `parts == 1` 경로를 `fork` 경유로 바꾼 것은 **계측만** 바꾸고 동작은
바꾸지 않는다. 같은 `job` 을 같은 순서로 같은 출력에 쓴다. `soulshale-world` 의 트래커에는 이미
`serial`(1스레드)과 `parallel`(4스레드, 역순 fork)의 출력이 같은지 보는 시험이 있고
(`tracking/chunk/tests.rs`), `soulshale-test --lib` 과 `soulshale-server --lib` 가 통과했다.

### 7.1 parity 간헐 실패 — 재현되지 않음

`worklog/27` §7.1 의 미해결 항목. 이 턴에 `fast_scenarios`(545개)를 6회 더 실행했다
(attempt 4~7, 그 뒤 2회). **모두 exit 0** 이었다. 누적 **14회 중 1회 실패, 이후 13회 재현 없음.**

패닉 메시지를 한 번도 확보하지 못했으므로 원인은 **모른다.** 계측 코드 변경이 타이밍 민감
시나리오를 드러냈을 가능성과 무관한 기존 간헐 실패일 가능성을 구분하지 못했다.
"재현되지 않으니 문제없음"으로 처리하지 않고 미해결로 남긴다.

---

## 8. 남은 문제와 다음 단계

### 8.1 이번에 확인하지 못한 것

| 항목 | 상태 |
|---|---|
| `deliver_parts` 의 중복 질의 | 코드상 사실. **벤치마크로 도달 불가**(틱당 효과 437개 미만). 측정 경로 없음 |
| `FanOut` 의 `jobs > 1` | `pairs >= 65 537` 필요. 이 벤치마크로 도달 불가. 미측정 |
| `MovesAhead::answer` 의 명중률 | 계측 없음. §6.3 의 의문 미해결 |
| `AHEAD_MIN_PLAYERS` 의 올바른 값 | §6.2 — 한 워크로드로 확정 불가 |
| 300p 의 −6.8 % | 단일 실행. 산포 안 |

### 8.2 다음 작업

1. **`deliver` 측정 경로 확보.** `scale_bench` 가 틱당 437개 이상의 효과를 만들도록 하거나,
   `PARALLEL_PAIRS` 를 낮춘 측정 전용 시나리오를 추가한다. 그 전에는 `deliver` 를 고치지 않는다.
2. **`MovesAhead::answer` 명중률 계측** → §6.3 의 두 가능성 중 어느 쪽인지 확정.
3. `inside_ahead` / `players_inside_blocks` 도 같은 방식으로 명중률을 잰다.
4. 미리 계산 패스의 A/B 를 실제 충돌이 많은 워크로드(지형이 복잡한 곳, 물속, 엘리트라)로 확장.
5. `jobs > 1` 을 만드는 시나리오(뷰어 수 × 추적 엔티티 수를 크게) 확보 → `FanOut` 의
   `send_batch` 배수가 실제로 문제인지 측정.
6. `worklog/28` §7 권고(Horizon 방식 per-section change counter) 검토 — 이번에는 손대지 않았다.

### 8.3 검증자 격차 상태

| 격차 | 상태 |
|---|---|
| Critical §3(참조 서버 차등 시험·명세 독립 퍼징·프로퍼티 기반·변이·분기 커버리지·실제 클라이언트·바닐라 월드·장시간 추적) | **미해결** |
| Critical §4(조사 목록) | `worklog/28` 로 채움. 재평가 전 |
| Critical §5(외부 산업 기술) | `worklog/29` 로 채움. 재평가 전 |
| Critical §6(핵심 아키텍처 구현) | **미해결** — 측정으로 원인을 좁혔을 뿐. 이번 턴의 구현은 계측 수정 2건 |
| High §10(캐시 미스·메모리 대역폭·락 경합·입력 대기·동시 접속자·청크 처리량·저장 지연) | **미해결** |
| High §7(핫스팟) | **부분** — 병렬 경로만 |
| High §9(퍼징·동시성 검증·장애 주입) | **미해결** |
| Medium §2(감사 문서) / §12·§13(출처·라이선스·수정 이력) | **미해결** |

---

## 9. 재현 명령

```powershell
$env:CARGO_TARGET_DIR='C:\soulshale-target'
$env:SOULSHALE_NO_AUTO_CLEAN='1'
$m='C:\Users\ghdrl\Documents\코딩\Desperado\soulshale\Cargo.toml'

cargo check --manifest-path $m --workspace --all-targets
cargo test  --manifest-path $m -p soulshale-test --lib --no-fail-fast
cargo test  --manifest-path $m -p soulshale-server --lib
cargo test  --manifest-path $m -p soulshale-test --profile release-fast --test scale_bench --test scale_bench_res --no-run
cargo test  --manifest-path $m -p soulshale-test --profile release-fast --test parity --no-run

$plain='C:\soulshale-target\release-fast\deps\scale_bench-5f2edc78b44d185e.exe'
$env:TICKS='200'; $env:WARMUP='20'; $env:SOULSHALE_BENCH_SPLIT_BATCHES=''

# 틱 전체 + 단계별
$env:PLAYERS='200'; $env:MOBS='200'; $env:HELPERS='0,7'
& $plain --ignored --nocapture --exact scale_bench_sweep
foreach ($h in 0,1,2,4,7) { $env:HELPERS="$h"; & $plain --ignored --nocapture --exact scale_bench_phases }

# 300p
$env:PLAYERS='300'; $env:MOBS='200'; $env:HELPERS='0,7'
& $plain --ignored --nocapture --exact scale_bench_sweep

# 미리 계산 A/B (ABBA)
$env:PLAYERS='200'; $env:MOBS='200'; $env:HELPERS='7'
foreach ($o in 'A','B','B','A') {
  if ($o -eq 'A') { $env:SOULSHALE_AHEAD_MIN_PLAYERS='' } else { $env:SOULSHALE_AHEAD_MIN_PLAYERS='100000' }
  & $plain --ignored --nocapture --exact scale_bench_sweep
}
```

`SOULSHALE_AHEAD_MIN_PLAYERS` 는 측정 전용 오버라이드다. 값을 주면 `AHEAD_MIN_PLAYERS` 를
그 값으로 **올릴 수만** 있고(빈 값이면 컴파일된 상수), 프로덕션 기본값은 바뀌지 않는다.

---

## 10. 변경한 파일

| 파일 | 변경 |
|---|---|
| `crates/soulshale-world/src/tracking/chunk.rs` | `map_parts` 의 `parts == 1` 경로를 `fork` 경유로 (계측 대칭) |
| `crates/soulshale-game/src/level/tiles.rs` | `Phases::map` 의 `parts == 1` 경로를 `fork` 경유로 (계측 대칭) |
| `crates/soulshale-server/src/compute.rs` | `timed_into(counter, body)` 추가 |
| `crates/soulshale-server/src/players.rs` | `FanOut` fill/send 분리 카운터 + `fan_out_stats()`, `works_ahead` 측정 오버라이드 |
| `crates/soulshale-server/src/lib.rs` | `timed_into`, `fan_out_stats` 재-export |
| `crates/soulshale-test/src/scale_bench.rs` | 스윕이 fan-out 한 줄을 출력 |
| `worklog/27-parallel-overhead-attribution.md` | §4.1.1·§4.1.2 정정 블록 추가 |
| `worklog/30-corrected-parallel-attribution.md` | 이 문서 |
