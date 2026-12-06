# 12 — 브레인 AI 비용: 측정과 원인 배제

날짜: 2026-12-06
대상: `crates/soulshale-game/src/mob/brain/*`, `crates/soulshale-game/src/mob/fam/*`
측정 코드: `crates/soulshale-test/tests/mob_bench.rs` (`#[ignore]`), **엔진 코드 변경 없음**

## 목적

`worklog/11` 에서 villager 1 000마리가 다른 몹의 2.1× 라는 것을 측정했다.
Lithium 은 POI 조회가 최대 이득이라고 지목하지만, Soulshale 는 이미 POI 컬럼 인덱스를
가지고 있다(`worklog/01`). 그래서 **POI 가 원인이 아닐 가능성**이 있었다.
이 문서는 가설을 세우고 측정으로 좁힌 기록이다.

## 측정 1 — 종류별 비용은 "브레인 AI 인가" 로 갈린다

`Family`(`mob/fam/mod.rs:47-69`)별로 묶으면:

| 종류 | 계열 | p50 (1 000마리) |
|---|---|---:|
| bat | Wildlife | 2.83 ms |
| cow | Wildlife | 3.29 ms |
| sheep | Wildlife | 3.35 ms |
| zombie | Undead | 3.66 ms |
| cod | Wildlife | 3.73 ms |
| goat | Brainy | 4.35 ms |
| sniffer | Brainy | 5.27 ms |
| armadillo | Brainy | 5.87 ms |
| **villager** | **Village** | **6.96 ms** |
| **wandering_trader** | **Village** | **7.49 ms** |
| **piglin** | **Brainy** | **11.82 ms** |

(COUNT=1000, TICKS=100, HELPERS=0, 직렬)

- Goal AI 계열(Wildlife, Undead): **2.83–3.73 ms**
- Brain AI 계열(Brainy, Village): **4.35–11.82 ms**

**브레인 AI 는 Goal AI 의 1.3–3.6× 다.** villager 는 브레인 몹 중에서도 비싼 쪽이지만
**이상치가 아니다.** wandering_trader 가 villager 보다 더 비싸고, piglin 은 3.6× 다.

### 중요한 배제: POI 가 아니다

`wandering_trader` 는 villager 와 같은 `Family::Village` 이지만 직업 사이트 POI 를
쓰지 않는다. 그런데도 7.49 ms 로 villager(6.96 ms) 보다 비싸다.
→ **직업 사이트 POI 조회가 villager 비용의 주된 원인이 아니다.**
(POI 인덱스가 이미 있다는 점과도 일치한다.)

## 측정 2 — villager 는 몹 수에 선형이다

COUNT=250/500/1000/2000/4000, TICKS=200, 직렬.

| COUNT | p50 | 몹당 p50 |
|---:|---:|---:|
| 250 | 1.12 ms | 4.48 µs |
| 500 | 3.30 ms | 6.60 µs |
| 1 000 | 6.73 ms | 6.73 µs |
| 2 000 | 13.96 ms | 6.98 µs |
| 4 000 | 29.69 ms | 7.42 µs |

500 → 4 000(8배)에서 몹당 비용은 6.60 → 7.42 µs 로 **12% 늘 뿐**이다.
**O(n²) 성분은 없다.** 4 000마리에서 조금 올라가는 것은 영역이 넓어져
청크·섹션 접근이 흩어지는 것으로 보인다 — **추정이며 확인하지 않았다.**

주의: 이 배치는 몹을 3블록 간격으로 놓으므로 **밀도가 일정**하다.
따라서 "이웃 수에 비례하는 비용"은 여기서 O(n²) 로 나타나지 않고 **몹당 상수**로 보인다.
이웃 수 의존성은 이 측정으로 걸러지지 않는다.

## 측정 3 — 센서와 충돌은 주된 원인이 아니다

엔진 코드를 바꾸지 않고 환경변수로 설정만 바꿨다.
모든 규칙은 `SOULSHALE_<KEY>` 로 덮어쓸 수 있다(`soulshale-config/src/lib.rs:9-12`).
점은 `__`, 대시는 `_` 로 바뀐다.

```
SOULSHALE_PERFORMANCE__MOBS__SENSOR_INTERVAL_SCALE=8
SOULSHALE_PERFORMANCE__COLLISIONS__MAX_ENTITY_COLLISIONS=8
```

villager 1 000마리, TICKS=200, 직렬:

| 설정 | p50 | 기준선 대비 |
|---|---:|---:|
| 기준선 | 6.98 ms | — |
| 기준선 (반복) | 7.22 ms | — |
| `sensor-interval-scale = 8` | **6.22 ms** | **−11 %** |
| `max-entity-collisions = 8` | 7.21 ms | ±0 % (잡음) |

기준선은 6.98 / 7.22 ms 로 ±3 % 흔들린다.

- **센서 주기를 8배로 늘리면 11 % 줄어든다.** 즉 센서 작업은 villager 틱의
  약 12 % 다. 주된 원인이 아니다.
- **충돌 상한은 효과가 없다.** 이 배치는 몹이 3블록 간격이라 서로 거의 닿지 않는다.

두 설정 모두 바닐라와 다른 동작을 만든다(센서: 브레인 몹이 최대 1초 늦게 알아챔,
충돌: 군중이 느리게 퍼짐). **기본 호환 프로필의 최적화가 아니라 공격적 프로필의 선택지**이며,
여기서는 비용 배분을 재는 도구로만 썼다.

## 남은 87 %

센서(~12 %)와 충돌(~0 %)을 빼면 **약 87 % 가 아직 배분되지 않았다.**
후보는 다음이다.

- `brain::tick` 코어(`brain/mod.rs:769-849`): `forget_outdated`, 행동 시작 선택, 실행 중인 행동 틱.
- 행동 자체의 작업: 경로 요청, POI 조회, 무작위 위치 탐색.
- `living::tick` 의 공통 부분(`living.rs:72-138`): `base_tick`, `ai_step`, 몸통 회전.

`brain::tick` 코어는 읽어 보았고 **명백한 전수 스캔은 없다.**
`by_priority`(행동 목록)를 한 번 훑는 것이 전부이고 그 길이는 행동 수로 묶여 있다.
`running` 벡터는 매 틱 `clear` 후 `extend` 로 다시 채우지만 용량을 재사용한다.

`sensing.rs` 에는 선형 탐색이 있다.
`visible_contains`(`sensing.rs:189-197`)가 `v.entities.iter().position(...)` 로
보이는 엔티티 목록을 선형으로 찾는다. 이 목록의 크기는 `NearestLivingEntities` 센서가
채우므로 **이웃 수에 비례**한다. 측정 2 의 주의 사항대로 이 비용은 위 측정에서
몹당 상수로 묻혀 있다. **얼마나 자주 호출되는지는 측정하지 않았다.**

## 다음 단계

함수 단위 배분이 필요하다. 이 환경에는 샘플링 프로파일러가 없다
(`cargo xtask callgrind` 는 Linux valgrind, 원격 벤치마크 서버는 없음).
가능한 방법:

1. `brain::tick` 과 `living::tick` 의 단계에 `Instant` 계측을 **임시로** 넣고
   벤치마크를 돌린 뒤 되돌린다. 1 000몹 × 단계당 2회 × 약 25 ns ≈ 틱당 0.3 ms(6 %)의
   오버헤드가 예상되며, 비율만 읽는다.
2. `visible_contains` 호출 횟수와 목록 크기를 세는 계측.

**아직 어느 쪽도 하지 않았다.**

## 미검증

- 남은 87 % 의 배분. 위 참조.
- `visible_contains` 의 호출 빈도와 목록 크기.
- 이웃 수가 일정하지 않은 경우(밀집 배치가 아닌 경우)의 비용.
- 플레이어가 있는 경우. 이 측정은 전부 플레이어 없는 평지 밤 시나리오다.
- `performance.mobs.path-nodes-per-tick` 의 효과. 경로 탐색이 실패하면 재시도가 늘어
  결과가 모호하므로 측정하지 않았다.
- 실제 서버 틱 시간. 위 수치는 `mob_bench` 하네스(네트워크 없음, 청크 메모리) 기준이다.
