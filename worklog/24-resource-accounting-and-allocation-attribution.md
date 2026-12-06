# 24. 자원 계측 — 할당량·메모리·CPU 시간·코어 사용과 틱 단계별 할당 배분

날짜: 2026-12-06
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §7(전체 실행 경로 — 할당·메모리), §10(성능 검증 — 메모리·할당량·코어별 CPU·스레드 대기), §6(병렬 실행의 실제 효율)

---

## 0. 왜 이 측정이 필요했나

`worklog/17` 은 틱 시간(mean/p50/p95/p99/max), 패킷 수·바이트, 틱 단계 배분, 헬퍼 스레드 스윕을
측정했다. §10 이 요구하는 항목 중 **틱 시간만으로는 답할 수 없는 것**이 남아 있었다.

| §10 항목 | 이전 상태 |
|---|---|
| 메모리 사용량 | **없음** |
| 할당량(할당 횟수·바이트) | **없음** |
| 코어별 CPU 사용량·CPU 시간 | **없음** (벽 시간만) |
| 락 경합·스레드 대기 | **없음** (간접 지표도 없음) |
| 병렬 작업의 CPU 효율 | **없음** ("헬퍼 7이 −15 % 빠르다"만 있고, 그 대가로 CPU 를 얼마나 썼는지는 없음) |

특히 `worklog/17` 의 "헬퍼 스레드는 −15.4 % 빠르다"는 **벽 시간만** 보고한 값이다. 헬퍼가
실제로 일을 나눈 것인지, 아니면 CPU 를 태우며 기다린 것인지는 구분되지 않았다.
이 문서는 그 항목들을 측정하고, 측정 과정에서 **측정 도구 자체가 결과를 오염시키는 경우**를
교차 측정으로 밝힌다.

---

## 1. 구현

### 1.1 `procstat` — 계수 할당자 + 프로세스 카운터 (`crates/soulshale-test/src/procstat.rs`)

- `CountingAlloc<A>`: `GlobalAlloc` 래퍼. `alloc`/`alloc_zeroed`/`dealloc`/`realloc` 마다
  프로세스 전역 원자 카운터(`ALLOC`)를 갱신한다. 할당 횟수, 해제 횟수, 재할당 횟수,
  요청 바이트, 현재 살아 있는 바이트, 최대 살아 있던 바이트.
- `ProcessSnapshot::capture()`: 프로세스 전체(모든 스레드)의 커널·사용자 CPU 시간, 워킹 셋,
  최대 워킹 셋, 페이지 폴트.
  - Windows: `GetProcessTimes` + `GetProcessMemoryInfo`(`kernel32`, `psapi`)를 직접 FFI 로
    선언한다. 새 의존성은 없다.
  - 그 외: `/proc/self/stat`(utime·stime)과 `/proc/self/status`(VmRSS·VmHWM).
- **계수 할당자는 기본 설치가 아니다.** 벤치마크 바이너리만 `#[global_allocator]` 로 설치하고,
  나머지(패리티 포함)는 카운터가 0 으로 남는다.

### 1.2 `scale_bench` 의 `Resources` (`crates/soulshale-test/src/scale_bench.rs`)

측정 구간을 **`world.step_timed()` 전후로만** 잡았다. 하네스 자신의 패킷 송신, 스트림 회수,
패킷 이름 문자열, 청크 정착은 구간 밖이므로 서버 틱의 값만 남는다.

`Run` 에 `resources: Resources` 가 추가되었고, 틱마다 다음을 누적한다.

- 할당 횟수·해제·재할당·요청 바이트·최대 살아 있던 바이트
- 커널/사용자 CPU 시간(100 ns 단위), 벽 시간
- 워킹 셋, 최대 워킹 셋, 페이지 폴트

파생값: `allocs_per_tick`, `bytes_per_tick`, `cpu_ms_per_tick`,
**`cores()` = CPU 시간 / 벽 시간** — 그 틱이 실제로 쓴 코어 수.

### 1.3 새 벤치마크 바이너리 `crates/soulshale-test/tests/scale_bench_res.rs`

계수 할당자를 `std::alloc::System` 위에 씌워 설치한다(안쪽 할당자는 기존 `scale_bench` 와
동일하게 유지해 할당자 차이로 인한 혼입을 없앤다). 두 시험:

- `scale_bench_resources` — 시나리오 × 헬퍼 수 자원 계측
- `scale_bench_alloc_phases` — `/soulshale profile` 보고서에 할당 배분을 넣은 실행

### 1.4 서버 쪽 할당 프로브 (`crates/soulshale-server/src/allocprobe.rs`, `profiler.rs`)

프로파일러는 단계별 **시간**만 재고 있었다. 할당 프로브를 설치하면 단계별 **할당 횟수와
바이트**도 보고서에 실린다.

- `soulshale_server::allocprobe::set_alloc_probe(Box<dyn Fn() -> AllocCounters + Send + Sync>)`
  — `OnceLock` 하나. **설치된 프로브가 없으면 프로파일러는 시간만 잰다.** 프로덕션 경로의
  비용은 프로파일이 돌 때만 드는 `OnceLock` 읽기 하나.
- `WorldProfile` 에 `allocs`/`bytes` 배열과 `last_alloc` 기준선. `lap()` 이 프로브를 읽어
  직전 lap 이후의 증가분을 그 단계에 귀속한다.
- `begin_tick()` 에서 기준선을 다시 잡는다. **이것이 없으면 다른 월드의 틱 전체가 그 월드
  첫 단계에 귀속된다**(§4.2 의 실제 버그).

---

## 2. 검증

| 항목 | 결과 |
|---|---|
| `cargo test -p soulshale-test --lib procstat` | 2 passed / 0 failed |
| 상태 해시 (helpers 0 vs 7, 4개 시나리오) | 전부 동일 — 계측이 관측 상태를 바꾸지 않는다 |
| 패킷 수·바이트 (helpers 0 vs 7) | 전부 동일 |
| `cargo check --workspace --all-targets` | EXIT=0 |

변이 확인: `begin_tick()` 의 기준선 갱신을 제거하면 the_nether/the_end 의 `network in` 행이
오버월드 틱 전체(22 426 allocs/tick, 2 877.7 KiB/tick)를 그대로 물려받아 표의 합이 실제
측정치의 3 배가 된다. 다시 넣으면 표의 합이 측정치와 맞는다(§4.2).

---

## 3. 자원 계측 결과 (`release-fast`, 200틱 + 워밍업 20, 단일 실행)

`scale_bench_res --exact scale_bench_resources`

| 시나리오 | helpers | mean ms | allocs/tick | KiB/tick | reallocs/tick | CPU ms/tick | 코어 | 워킹 셋 (최대) MiB | 페이지 폴트 |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|
| 200p / 200m | 0 | 4.166 | 19 320 | 2 874.1 | 2 337 | 4.297 | 1.03 | 105.2 (164.6) | 1 323 |
| 200p / 200m | 7 | 4.800 | 19 389 | 2 898.7 | 2 371 | 9.766 | 2.03 | 117.6 (173.9) | 896 |
| 200p / 0m | 0 | 2.425 | 13 156 | 2 018.9 | 1 382 | 2.500 | 1.03 | 100.6 (157.2) | 1 137 |
| 200p / 0m | 7 | 2.994 | 13 215 | 2 033.5 | 1 399 | 7.344 | 2.45 | 106.9 (166.3) | 867 |
| 32p / 1000m | 0 | 4.935 | 4 754 | 729.9 | 842 | 4.688 | 0.95 | 92.2 (101.7) | 555 |
| 32p / 1000m | 7 | 5.489 | 4 782 | 741.4 | 861 | 5.625 | 1.02 | 91.7 (106.4) | 294 |
| 1p / 1000m | 0 | 4.444 | 773 | 226.9 | 434 | 3.906 | 0.88 | 84.7 (90.8) | 327 |
| 1p / 1000m | 7 | 4.550 | 775 | 230.9 | 444 | 4.219 | 0.93 | 85.1 (98.2) | 241 |

### 3.1 읽을 수 있는 사실

1. **할당량은 플레이어 수에 비례한다.** 200p/0m(몹 0마리)이 2 019 KiB/tick, 1p/1000m(몹 1000마리)이
   227 KiB/tick. 플레이어 1명당 약 10 KiB/tick, 66 allocs/tick. 몹 1000마리는 227 KiB/tick 이다.
   → **할당 병목은 몹이 아니라 플레이어 트래킹·네트워크 경로에 있다.**
2. **200p/200m 은 틱당 2.87 MiB 를 할당한다.** 20 TPS 로 환산하면 초당 약 57 MiB. 할당자가
   이 양을 감당하고 있지만, 캐시 미스와 페이지 폴트의 원천이며 §7 의 "불필요한 객체 생성·
   할당·복사 제거"가 이 경로에서 가장 큰 값을 갖는다.
3. **워킹 셋은 85–118 MiB, 최대 90–174 MiB.** 200틱 구간의 페이지 폴트는 240–1 323 회로 작다.
   즉 메모리 사용량은 이 시나리오 규모에서 문제가 아니고, 문제는 **할당률**이다.
4. **헬퍼 스레드는 CPU 를 태운다.** 200p/0m 에서 helpers 7 은 CPU 7.344 ms/tick 에 벽 2.994 ms
   (코어 2.45), helpers 0 은 CPU 2.500 ms/tick 에 벽 2.425 ms(코어 1.03). **벽 시간 이득 없이
   CPU 가 2.9 배**가 되는 구간이 존재한다. 커널 시간이 0.08–0.08 ms 에서 **1.95 ms** 로 늘어나는
   것이 그 증거다 — `PhaseThreads` 의 `Mutex`+`Condvar` 대기·전환 비용이다.
5. **1p/1000m 의 코어 값이 0.88–0.93** 이다. CPU 시간이 벽 시간보다 짧다 = 틱 스레드가 그만큼
   **blocked/idle** 상태였다. 측정 구간 밖의 청크 정착(settle 0.003 ms)이 아니라 틱 내부의
   대기다. 200p 시나리오에서 1.03 인 것과 대비된다.

---

## 4. 틱 단계별 할당 배분 (200p / 200m, helpers 0)

`scale_bench_res --exact scale_bench_alloc_phases` (221틱, 4.03 ms/tick)

| 단계 | ms/tick | allocs/tick | KiB/tick |
|---|---:|---:|---:|
| **overworld: entity tracking** | **1.355** | **14 951** | **1 568.7** |
| overworld: network out (flush) | 0.629 | 4 322 | 857.8 |
| overworld: player actions | 0.125 | 1 288 | 207.8 |
| overworld: entities | 0.995 | 429 | 68.6 |
| overworld: player ticks | 0.522 | 404 | 64.2 |
| overworld: chunk system (load, light) | 0.053 | 134 | 44.0 |
| overworld: mob spawning | 0.047 | 17 | 23.1 |
| overworld: chunk sending | 0.004 | 1 | 4.7 |
| overworld: network in (packets) | 0.241 | 15 | 0.6 |

표의 합은 약 21 560 allocs/tick, 2 839 KiB/tick 로, §3 의 틱 구간 측정(19 320 + 2 337 재할당,
2 874 KiB)과 일치한다.

### 4.1 핵심 발견 — 트래킹이 할당량의 55 %, 할당 횟수의 69 %

`entity tracking` 은 시간의 33.6 % 를 쓰면서 **할당 바이트의 55 %, 할당 횟수의 69 %** 를 쓴다.
와이어로 나가는 바이트는 틱당 282 KB(`worklog/17`)인데 트래킹이 할당하는 것은 1 568 KiB —
**전송 바이트의 5.5 배**다. 즉 인코딩된 패킷 본문之外에 중간 버퍼·`Arc`·배치 조립이
그만큼 할당된다.

`network out (flush)` 은 857.8 KiB/tick 을 할당하면서 시간은 0.629 ms 다.

### 4.2 측정 중 발견한 버그 (수정됨)

프로브를 처음 넣었을 때 `the_nether`/`the_end` 의 `network in` 행이 **각각 22 426 allocs/tick,
2 877.7 KiB/tick** 으로 나왔고, 표 전체 합이 실제 측정의 3 배였다. 원인은 월드마다
`WorldProfile` 이 자기 기준선만 갖는 것이었다. 오버월드 틱이 끝난 뒤 네더가 첫 lap 을 찍으면
오버월드 틱 전체가 네더의 첫 단계에 귀속된다. `begin_tick()` 에서 기준선을 다시 잡도록 고쳤다.

---

## 5. 측정 타당성 — 계수 할당자가 멀티스레드 측정을 오염시킨다

§3 표에서 helpers 7 은 **helpers 0 보다 느리다**(200p/200m 4.166 → 4.800, 200p/0m 2.425 → 2.994).
그런데 `worklog/17` 의 ABBA 4회 교대 측정은 helpers 7 이 −15.4 % 빠르다고 보고했다.
같은 세션에서 **계수 할당자 없는** `scale_bench` 바이너리로 교차 측정했다(2회 반복).

| 시나리오 | helpers | 계수 있음 mean ms | 계수 없음 mean ms (2회) |
|---|---:|---:|---:|
| 200p / 0m | 0 | 2.425 | 2.043 / 2.045 |
| 200p / 0m | 7 | **2.994** | **1.810 / 1.817** |
| 200p / 200m | 0 | 4.166 | 3.588 / 3.658 |
| 200p / 200m | 7 | **4.800** | **3.296 / 3.510** |

**결론: 계수 할당자의 공유 원자 카운터가 멀티스레드 실행을 오염시킨다.** 할당마다
`ALLOC` 의 원자 변수를 8개 스레드가 함께 두드리기 때문에 캐시 라인이 경합한다.
계수 없는 바이너리에서는 helpers 7 이 −11.4 %(200p/0m), −8.1 %(200p/200m) 빠르다.

따라서:

- **계수 있는 바이너리의 벽 시간은 최적화 비교에 쓰지 않는다.** 할당량·CPU·메모리 전용이다.
- **할당량·CPU·메모리 값 자체는 유효하다.** 카운터는 관측 상태를 바꾸지 않고, 상태 해시와
  패킷 수·바이트가 전 헬퍼 수에서 동일하다.
- 계수 오버헤드는 단일 스레드에서도 있다: 200p/0m helpers 0 에서 2.425 vs 2.043(+18.7 %),
  200p/200m 에서 4.166 vs 3.588(+16.1 %).

### 5.1 단계 배분 표의 한계

- 카운터는 **프로세스 전역**이다. 다른 월드와 헬퍼 스레드의 할당이 "지금 열려 있는 단계"에
  귀속된다. helpers 0 이라 스레드 오염은 없고, 다른 월드는 이 시나리오에서 할당을 거의 하지
  않는다(표의 nether/end 행이 1 allocs/tick).
- 하네스의 인메모리 클라이언트(`Capture::send_shared`)가 수신 패킷마다
  `packet.body().to_vec()` 로 **복사본을 만든다**. 이 복사는 실제 소켓 버퍼 복사에 해당하는
  비용이지만, 그 전부가 서버 코드는 아니다. 전송 바이트가 틱당 282 KB 이므로 이 복사가
  차지하는 몫은 최대 수백 KiB 다. **트래킹 1 568 KiB 중 1.2 MiB 이상은 서버 쪽 할당이다.**
  이 비율을 정확히 재려면 "클라이언트 복사 없음" 모드가 필요한데 아직 없다(§7).
- 프로파일러 자체의 할당(엔티티별 맵, 보고서 문자열)도 계수된다.

---

## 6. 이 측정이 §6·§7 에 주는 결론

1. **현재의 병렬 틱 단계는 CPU 효율이 나쁘다.** 200p/0m 에서 helpers 7 은 벽 −11.4 % 를 위해
   CPU 를 2.5 ms → 7.3 ms 로(2.9 배) 쓴다. 커널 시간 0.08 → 1.95 ms 는 `PhaseThreads` 의
   `Mutex`+`Condvar` 대기다. 실제 서버의 스케줄러(`compute`)도 같은 구조인지 확인하고,
   대기 없는 작업 큐나 스핀 대기 혼합으로 바꿀 가치가 있다.
2. **다음 최적화 대상은 몹이 아니라 트래킹·팬아웃이다.** `worklog/11`–`15` 가 다룬 몹 틱은
   200p/200m 에서 시간의 24.7 %, 할당 바이트의 2.4 % 다. 트래킹은 시간 33.6 %, 할당 55 %.
3. **구체적 후보** (아직 가설, 구현·측정 전):
   - 트래킹 패킷을 뷰어마다 복사하는 대신 `Arc<SharedPacket>` 를 그대로 유지하고
     송신 시점에 `writev`/배치로 내보내기. `FanOut` 이 "뷰어당 배치 1개"를 만드는 단계에서
     바이트 복사가 일어난다.
   - 패킷 인코딩 버퍼 재사용(틱당 1회 할당).
   - `send_shared` 가 뷰어마다 `to_vec()` 하는 하네스 경로는 실제 서버 경로가 아니므로,
     서버 쪽 수치와 분리해서 봐야 한다.

### 6.1 할당 지점 후보 — `encode_update` (코드 확인, 계측은 다음 단계)

`FanOut::run`(`crates/soulshale-server/src/players.rs:99-208`)은 이미 정교하다. 프레임을 아레나에
한 번 인코딩하고, 같은 뷰어 목록을 공유하는 인접 메시지를 하나의 run 으로 합치고,
뷰어별 배치는 직전 틱 크기로 용량을 잡는다. 즉 **뷰어 팬아웃 자체는 재사용 구조**다.

남는 할당은 인코딩 앞단이다.

- `soulshale_game::player::encode::encode_update(message, entities) -> Option<Encoded>`
  (`crates/soulshale-game/src/player/encode.rs:895`), `pub type Encoded = Vec<Arc<SharedPacket>>`
  (`:28`). **메시지마다 `Vec` 하나, 패킷마다 `Arc<SharedPacket>` 하나(그 안에 본문 `Vec<u8>`)** 를
  새로 만든다. 200p/200m 은 틱당 16 029 패킷이므로 메시지당 2~3회 할당이면 트래킹의
  14 951 allocs/tick 과 같은 자릿수가 된다.
- `FanOut` 은 그 뒤에 `encode_frame(packet.body(), …)` 로 아레나에 **다시** 프레임을 쓴다.
  즉 본문이 두 번 만들어진다(패킷 본문 → 아레나 프레임).

**다음 단계(계측 → 구현 → A/B)**: `encode_update` 를 호출자 소유의 스크래치 버퍼에 쓰는
형태로 바꾸거나, `SharedPacket` 을 거치지 않고 아레나에 직접 인코딩하는 경로를 추가한다.
플러그인 `tap`(`Stage::Broadcast`/`Stage::Receiver`)이 `SharedPacket` 을 요구하므로,
그 경로와 바닐라 경로를 분리해야 한다. 검증은 `stream_identity`(바이트 동일)와
이 문서의 할당·CPU 계측으로 한다.

---

## 7. 남은 문제 / 아직 측정하지 못한 것

§10 요구 항목 중 이 문서로도 채워지지 않은 것:

- **CPU 캐시 미스·메모리 대역폭**: 이 환경에 `perf` 가 없다. `xtask/src/callgrind.rs` 가 있으나
  Linux `valgrind` 가 필요하다.
- **락 경합의 직접 측정**: 커널 시간으로 간접 확인했을 뿐이다. 경합 지점별 계측은 없다.
- **청크 생성·로드·전송 처리량**: 이 문서에는 없다. `scale_bench` 의 청크는 정착된 청크이고
  신규 생성 부하가 아니다.
- **저장 지연·장애 복구 비용**: 하네스가 `MemoryStores` 를 쓰므로 디스크 저장을 측정하지 않는다.
- **플레이어 입력 대기**: 하네스는 패킷을 넣고 같은 틱에 처리되므로 구조적으로 1틱이다.
  실제 클라이언트 종단 시험(`xtask realclients`)이 필요하다.
- **코어 수 증가에 따른 확장성 곡선**: helpers 0/1/2/4/7 은 `worklog/17` 에 있으나 CPU 대비
  효율은 이 문서의 0/7 두 점만 있다.
- **안정적 동시 접속자 수**: 부하 생성기가 이 환경에 없다(원격 벤치 서버 없음).
- **"클라이언트 복사 없음" 모드**: §5.1 의 하네스 몫을 정확히 분리하려면 필요하다.

---

## 8. 재현 명령

```powershell
$env:CARGO_TARGET_DIR='C:\soulshale-target'
$env:SOULSHALE_NO_AUTO_CLEAN='1'

# 빌드
cargo test -p soulshale-test --profile release-fast --test scale_bench_res --no-run
cargo test -p soulshale-test --profile release-fast --test scale_bench --no-run

# 자원 계측 (할당량·CPU·메모리)
$env:TICKS='200'; $env:WARMUP='20'; $env:HELPERS='0,7'
$env:PLAYERS='200'; $env:MOBS='200'
& 'C:\soulshale-target\release-fast\deps\scale_bench_res-<hash>.exe' --ignored --nocapture --exact scale_bench_resources

# 틱 단계별 할당 배분 (한 번에 한 시험만)
$env:PLAYERS='200'; $env:MOBS='200'; $env:HELPERS='0'
& 'C:\soulshale-target\release-fast\deps\scale_bench_res-<hash>.exe' --ignored --nocapture --exact scale_bench_alloc_phases

# 계수 없는 벽 시간 (최적화 비교는 이쪽)
& 'C:\soulshale-target\release-fast\deps\scale_bench-<hash>.exe' --ignored --nocapture --exact scale_bench_sweep
```

단위 시험: `cargo test -p soulshale-test --lib procstat`
