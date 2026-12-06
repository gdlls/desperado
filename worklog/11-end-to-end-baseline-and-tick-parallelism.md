# 11 — 엔드투엔드 기준선과 엔티티 틱 병렬화 설계 후보

날짜: 2026-12-05
대상: `crates/soulshale-server/src/{world.rs,mobs.rs,compute.rs}`,
`crates/soulshale-test/src/phase_threads.rs`(신규), `crates/soulshale-test/tests/mob_bench.rs`
측정 코드: `mob_bench` (`#[ignore]`)

## 목적

`worklog/01`–`10` 은 전부 마이크로 벤치마크와 단위 시험이었다.
**실제 서버 틱 시간은 한 번도 재지 않았다.** 모든 worklog 가 "엔드투엔드 미측정"을
남은 문제로 적고 있었다. 이 문서는 그 공백을 메운다.

## 측정 경로

`crates/soulshale-test/tests/mob_bench.rs` 가 **이미 있었다**(#422).
`dimensions: true` 이므로 `server_world::factory` → `ServerWorld` = **실제 서버**다
(네트워크 없음, 청크는 메모리, 티켓은 블로킹, 백그라운드 작업 인라인).
`Execution::Serial` 은 `InlineScheduler` 를 뜻한다.

### 이번에 한 변경

| 파일 | 변경 |
|---|---|
| `soulshale-test/src/phase_threads.rs` (신규) | `stream_identity.rs` 안에 있던 `PhaseThreads` 스케줄러를 공개 모듈로 **이동**. 코드 내용은 그대로 |
| `soulshale-test/src/lib.rs` | `pub mod phase_threads;` + 문서 한 줄 |
| `soulshale-test/src/stream_identity.rs` | 로컬 정의 제거, `crate::phase_threads::PhaseThreads` 사용, 이제 남은 import 정리 |
| `soulshale-test/src/server_world.rs` | `pub fn with_phase_threads(spec, helpers)` 추가 (`with_scheduler` 는 `pub(crate)` 였다) |
| `soulshale-test/tests/mob_bench.rs` | `HELPERS=n` 환경변수, 출력에 `helpers` 추가 |

`ServerWorld::factory(spec, _execution)` 는 `_execution` 을 **무시한다**.
`ServerWorld::new` 가 항상 `InlineScheduler` 를 쓰기 때문이다.
그래서 병렬 틱 단계를 재려면 스케줄러를 직접 넣는 길이 필요했다.

## 결정성

같은 시나리오를 5회 돌린 상태 해시가 **모두 `b1c066487838657f`** 였다.
`HELPERS` 0/1/2/4/7 도 같은 해시였다.

→ 이 하네스의 틱은 결정적이고, **병렬 틱 단계가 관측 상태를 바꾸지 않는다.**
A/B 비교의 기준선으로 쓸 수 있다.

## 기준선 — 혼합 6종, COUNT=1000, TICKS=100, 직렬

`zombie, villager, cow, sheep, bat, cod` 1 000마리, 평지, 밤.

| 실행 | total | p50 | p99 |
|---|---:|---:|---:|
| 1 | 788.6 ms | 5.01 ms | 19.89 ms |
| 2 | 847.5 ms | 5.54 ms | 19.39 ms |
| 3 | 771.8 ms | 4.92 ms | 24.99 ms |
| 4 | 730.0 ms | 4.73 ms | 17.72 ms |
| 5 | 832.9 ms | 5.19 ms | 22.12 ms |

p50 은 4.7–5.5 ms 로 ±8% 안에 든다. **p99 는 17.7–25.0 ms 로 40% 넘게 흔들린다.**
p99 는 이 시나리오에서 신뢰할 수 있는 지표가 아니다.

## 규모 확장 — 혼합 6종, TICKS=100, 직렬

| COUNT | p50 | p99 | 1000마리 대비 |
|---:|---:|---:|---:|
| 1 000 | 5.19 ms | 22.12 ms | 1.0× |
| 4 000 | 19.71 ms | 54.19 ms | 3.8× |
| 10 000 | 48.06 ms | 138.50 ms | 9.3× |

**거의 선형이다.** 20 ms 틱 예산 기준으로 혼합 몹은 **4 000마리쯤에서 한계**에 닿는다.

## 고정 비용과 몹당 비용 — cow, TICKS=200

| COUNT | p50 | p99 | 몹당 p50 |
|---:|---:|---:|---:|
| 1 | 0.02 ms | 2.50 ms | — |
| 10 | 0.05 ms | 2.42 ms | — |
| 100 | 0.35 ms | 1.32 ms | 3.5 µs |
| 1 000 | 2.47 ms | 5.50 ms | 2.5 µs |
| 4 000 | 12.46 ms | 17.67 ms | 3.1 µs |

고정 틱 비용은 약 0.02 ms 로 무시할 수 있다.
몹당 비용은 2.5–3.1 µs/틱이고, 4 000마리에서 조금 올라간다
(영역이 넓어져 청크·섹션 접근이 흩어지는 것으로 보인다 — **추정이며 확인하지 않았다**).

## 측정 주의: TICKS 가 결과를 바꾼다

cow 1 000마리에서

- `TICKS=100` → p50 **3.29 ms**
- `TICKS=200` → p50 **2.47 ms**

앞부분 틱에 워밍업(경로 탐색, AI 초기화)이 섞여 중앙값이 올라간다.
**서로 다른 `TICKS` 로 잰 값은 비교할 수 없다.**

## 스레드 수 — 혼합 6종, COUNT=1000, TICKS=100

`HELPERS` = 틱 단계의 urgent 작업을 받는 보조 스레드 수(틱 스레드 제외).

| HELPERS | total | p50 | p99 | 상태 해시 |
|---:|---:|---:|---:|---|
| 0 | 832.9 ms | 5.19 ms | 22.12 ms | `b1c066487838657f` |
| 1 | 852.3 ms | 5.00 ms | 19.15 ms | `b1c066487838657f` |
| 2 | 777.8 ms | 5.21 ms | 18.31 ms | `b1c066487838657f` |
| 4 | 835.4 ms | 5.44 ms | 20.15 ms | `b1c066487838657f` |
| 7 | 767.0 ms | 5.14 ms | 18.73 ms | `b1c066487838657f` |

**스레드를 늘려도 빨라지지 않는다.** 8 논리 코어에서 7 보조 스레드까지 써도
p50 은 5.0–5.4 ms 안에 있다. 즉 **이 시나리오에서 기존 병렬 단계의 이득은 0**이다.

### 왜 그런가

`WorldMobs::tick_entities`(`mobs.rs:729-1126`)는 `TickCursor` 로 엔티티를 **하나씩 직렬로** 틱한다.
병렬인 것은 다음뿐이다.

- 틱 **뒤**의 경로 탐색(`mobs.rs:1071-1083`): `level.view()` 라는 읽기 전용 뷰에 대해 돈다.
- 플레이어 충돌·블록 워크의 선행 계산(`players.rs:270, 319`).
- 추적과 팬아웃(`progress.rs:311`, `waypoints.rs:718`, `survival/deliver.rs:193`).
- `performance.region-threading` 의 타일별 스폰·랜덤 틱(`world.rs:1083-1101`).

이 시나리오는 **플레이어가 없다.** 플레이어 충돌 선행 계산과 추적·팬아웃이 할 일이 없고,
경로 탐색은 몹 AI 가 경로를 자주 요청할 때만 일이 생긴다.
→ 몹만 밀집한 시나리오는 직렬 엔티티 틱이 전부다.

## 종류별 분해 — COUNT=1000, TICKS=100, 직렬

| 종류 | p50 | p99 |
|---|---:|---:|
| bat | 2.83 ms | 8.09 ms |
| cow | 3.29 ms | 8.55 ms |
| sheep | 3.35 ms | 8.24 ms |
| zombie | 3.66 ms | 9.76 ms |
| cod | 3.73 ms | **27.22 ms** |
| **villager** | **6.96 ms** | 20.01 ms |

**villager 가 다른 종류의 2.1× 다.** cod 는 p99 만 튄다(원인 미확정).

## 병렬 엔티티 틱의 구조적 제약 (코드 근거)

1. **소유권 분할이 없다.**
   `mob::tick(level: &Level, ents: &mut Entities, env: &mut Env, cx: &mut MobContext, id)`
   (`mob/mod.rs:1107-1113`) — 엔티티 하나가 **저장소 전체**에 쓰기 권한을 가진다.
   `level` 은 읽기 전용이라 블록 읽기는 안전하지만, 엔티티 간 쓰기는 자유롭게 일어난다.

2. **난수열이 틱 순서로 이어진다.**
   `Level::lend_random` / `restore_random`(`level/mod.rs:783-799`) — 레벨 난수 하나를
   엔티티마다 빌려 쓰고 돌려준다. `mobs.rs:990, 1050` 이 이를 매 엔티티 반복한다.
   → **바닐라와 같은 난수열을 유지하는 한 엔티티 틱은 직렬이다.**
   이것이 가장 단단한 제약이다.

3. **틱 사이 배리어.**
   엔티티 틱이 `cx.actions` / `cx.dragon_events` / `cx.discarded` 에 큐에 넣고,
   틱 사이에 `apply_actions` 가 레벨을 바꾼다(`mobs.rs:1052-1056`).
   다음 엔티티가 그 결과를 본다.

4. **순서 제약.** `riding::TickWalk` 가 승객을 차량 바로 뒤에 틱한다(`mobs.rs:836-848`).

## 외부 기술

### Folia

- 인접하지 않은 청크를 묶어 "독립 지역"을 만들고, 지역마다 **자기 틱 루프와 데드라인**을 준다.
  스케줄링은 EDF 类似(시작 시각 기준), 데드라인은 50 ms.
  <https://docs.papermc.io/folia/reference/overview/>
- 지역은 **병렬**로 틱하고 데이터를 공유하지 않는다. 플러그인 이벤트도 병렬로 호출된다.
  <https://github.com/PaperMC/Folia>
- 지역마다 자체 틱 카운터를 가진다. 바닐라의 전역 틱 순서를 보존하지 않는다.
- 지역 분할의 불변식 3개: 청크 홀더는 정확히 하나의 지역에 속한다 /
  병합 반경 안의 청크를 그 지역이 모두 소유한다 / 틱 중인 지역은 확장하지 못한다.
  <https://docs.papermc.io/folia/reference/region-logic/>

**Folia 는 "바닐라 정확성"을 포기하고 병렬화를 택했다.** Soulshale 의 기본 호환 프로필은
같은 선택을 할 수 없다. 병렬화가 필요하면 공격적 프로필의 명시적 설정이 된다.

### Lithium

Lithium 은 바닐라 동작을 바꾸지 않고 틱을 줄인다. 주요 항목과 Soulshale 의 상태:

| Lithium 항목 | Soulshale |
|---|---|
| POI 조회: 청크당 16회 스트림 조회 → 1회 (16–22×) | `worklog/01` 에서 컬럼 인덱스 적용 **완료** |
| 예약 블록 틱: 틱 중인 블록 수 n 에 대해 O(n) → O(1) | `soulshale-world/src/ticks` 가 우선순위 큐 — **O(1) 여부 미확인** |
| 엔티티 충돌·몹 밀집: 단순 박스 활용 | **미확인** |
| 데이터 트래커: 평면 배열, 락 제거 | `CoreColumns` SoA **완료** |
| 호퍼·컨테이너: 유휴 시 잠듦 | **미확인** |
| 레드스톤 와이어: 블록 상태 검사 축소(~35%) | `worklog/03` 에서 토치 토글 구조 변경 |

출처: <https://www.curseforge.com/minecraft/mc-mods/lithium>

Lithium 의 최대 단일 이득은 POI 조회이고 villager·pillager AI 가 주 대상이다.
Soulshale 는 POI 인덱스를 이미 가지고 있는데도 villager 가 2.1× 비싸다.
→ **POI 가 원인이 아닐 가능성이 있다. 측정하지 않았다.**

## 설계 후보

### 후보 1 — 바닐라 프로필: 직렬 유지, 읽기 전용 부분만 병렬 확대

이미 있는 패턴(경로 탐색을 틱 뒤로 미루고 읽기 전용 뷰에서 병렬)을 넓힌다.
**단, 이 시나리오에서 이득이 0 이었으므로 몹 밀집에는 효과가 없다.**
플레이어 밀집 시나리오에서는 의미가 있을 수 있으나 **그건 측정하지 않았다.**

### 후보 2 — 공격적 프로필: 엔티티별 난수 + 지역 분할 (Folia 식)

- 엔티티마다 결정적 시드에서 난수를 만든다 → **난수열이 바뀐다. 바닐라와 결과가 달라진다.**
- `&mut Entities` 구조로는 소유권 분할이 불가능하다. 저장소 재설계가 선행되어야 한다.
- 이득의 상한: 틱이 이미 2.5–3.1 µs/몹으로 선형이므로, 이상적으로는 코어 수만큼.
- 작업량이 매우 크고, 기본 프로필에는 넣을 수 없다.

### 후보 3 — 낙관적 병렬 + 재실행

엔티티를 병렬로 틱하되, 읽은 엔티티·블록이 그 사이에 바뀌었으면 직렬로 재실행한다.
결과는 바닐라와 같아야 한다. **하지만 난수열 문제가 남는다.**
병렬로 돌리면 난수 소비 순서가 달라지므로, 바닐라 프로필에서는 성립하지 않는다.

### 후보 4 — villager 틱 비용(측정된 2.1×)의 원인 분석

병렬화와 무관하게 **지금 바로 이득이 있을 수 있는 후보**다.
Lithium 은 POI 를 지목하지만 Soulshale 는 이미 인덱스를 가진다.
무엇이 villager 를 비싸게 하는지 측정부터 해야 한다.

## 미검증

- **플레이어가 있는 시나리오의 엔드투엔드 측정이 없다.** 플레이어 충돌 선행 계산·추적·팬아웃이
  실제로 이득을 내는지는 모른다.
- 이 하네스는 네트워크 없음, 청크 메모리, 백그라운드 작업 인라인이다.
  실제 청크 생성·저장·네트워크 부하는 포함되지 않는다.
- `performance.region-threading` 설정의 효과는 측정하지 않았다.
- p99 스파이크 원인 미확정. cod 1 000마리에서 p99 27.22 ms.
- villager 2.1× 의 원인 미확정.
- **바닐라/Paper 와의 동일 조건 비교가 없다.** 이 문서의 숫자는 Soulshale 단독 기준선이다.
- `PhaseThreads` 를 공개 모듈로 옮긴 뒤 `stream_identity` 검사를 다시 돌려 통과를 확인했다.
  `stream_identity_16_players` / `stream_identity_64_players` **2 passed, 0 failed**(94.95초).
  이 검사는 틱 단계를 인라인으로 돌린 실행과 보조 스레드로 돌린 실행의
  클라이언트 방향 패킷이 **틱마다 바이트 단위로 같은지** 비교한다.
  (두 시험은 `#[ignore]` 라서 `--ignored` 없이 돌리면 0개가 실행된다. 처음에 0 passed 를 보고
  통과라고 잘못 적었다가, `--ignored` 로 다시 돌려 확인했다.)