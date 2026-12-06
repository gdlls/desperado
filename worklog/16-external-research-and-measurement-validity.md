# 16. 외부 기술 조사 2건 통합과 측정 타당성 결함 발견

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.11`, Minecraft 26.3
목표 연결: §4(마인크래프트 서버 최적화 기술 연구), §5(외부 산업 고성능 기술), §6(핵심 시뮬레이션 아키텍처), §7(전체 실행 경로), §10(성능 검증)

---

## 0. 이 문서의 성격

> **후속 문서**: §4 조사는 `worklog/28` 이, §5 조사는 `worklog/29` 가 필수 목록 전체를 1차 출처와
> 함께 다시 조사해 채웠다. 그 과정에서 **이 문서의 서술 9건이 정정**되었다(라이선스 경계표의 저장소
> org, Horizon 라이선스, Leaf 바이너리 라이선스, C2ME 의 LGPL-3.0-only, Pumpkin 아일랜드의 현행
> 구현, DivineMC 스레드 스윕 수치, Luminol 라이선스 확정, Golem 이 Go 라는 사실). 정정 목록은
> `worklog/28` §5 에 있다. **이 문서의 수치와 판정은 정정된 범위에서만 유효하다.**

**코드 변경은 없다.** 두 건의 외부 조사(§4, §5)를 통합해 후보를 선별하고, 조사 과정에서
**지금까지의 모든 측정에 영향을 주는 타당성 결함 하나**를 발견해 기록한다.

조사 방법: `explore` 에이전트 2개에 병렬 위임. 두 에이전트 모두 1차 출처(소스 코드·패치·PR·
공식 벤치마크 문서)를 직접 열람하도록 요구했고, **자체 실측이 없는 프로젝트는 "측정 없음"으로
명시**하게 했다. 보고서 전문은 이 세션의 도구 출력에 남아 있다.

---

## 1. 발견한 측정 타당성 결함 — `release-fast` 로 모든 측정을 했다

`Cargo.toml:160-174`:

```toml
[profile.release]
lto = "fat"
codegen-units = 1
strip = true
panic = "unwind"

[profile.release-fast]
inherits = "release"
lto = false          # ← LTO 없음
codegen-units = 16   # ← 16개 코드 생성 단위
incremental = false
strip = false
```

**worklog 01–15 의 모든 성능 수치는 `release-fast` 프로파일에서 측정했다.**
(`worklog/00:58`, `01:83`, `03:111`, `04:32`, `05:101`, `09:29`, `10:35` — 전부 `--profile release-fast`.)

`release-fast` 는 "빠른 반복용"이라는 문서화된 목적(`Cargo.toml:166-168`)대로 **LTO 가 없고
코드 생성 단위가 16개**다. 실제 배포 바이너리는 `release` 다.

### 왜 이것이 문제인가

1. **절대값이 배포 바이너리와 다르다.** "2.5–3.1 µs/몹·틱"(`worklog/11`)은 `release` 에서
   더 낮을 가능성이 높다. 문헌상 LTO fat 은 10–20 % 이상, `codegen-units = 1` 은 그보다 작지만
   추가 이득을 준다(Rust Performance Book).
2. **크레이트 경계 인라이닝이 다르다.** 병렬 틱 단계는 `soulshale-server` ↔ `soulshale-game` ↔
   `soulshale-world` 경계를 넘는다. `lto = false` + `codegen-units = 16` 에서는 제네릭/`#[inline]`
   이 아닌 함수의 크레이트 간 인라이닝이 제한된다. **`worklog/11` 의 "보조 스레드 이득 0" 결론이
   이 프로파일의 산물일 가능성을 배제할 수 없다.**
3. **비율(배율)은 절대값보다 견고하지만 여전히 전이 보장이 없다.** `worklog/15` 의 4.23× 는
   `release-fast` 에서 잰 값이다.

### 해야 할 일

- [x] `scale_bench` 를 `--profile release` 로 빌드해 **동일 시나리오 A/B** 측정.
      → **`worklog/17` §9 에 결과 기록.** `release` 가 6–7 % 빠르고, 상태 해시는 두 프로파일에서
      동일하며, 헬퍼 이득은 프로파일을 바꿔도 유지된다.
- [ ] `mob_bench` 를 `release` 로 빌드해 "2.5–3.1 µs/몹·틱"을 정정한다.
- [ ] 마이크로 벤치마크(`worklog/01`·`03`·`05`·`10`·`13`·`15`)를 `release` 로 재현한다.

**지금까지의 어떤 수치도 무효가 되지 않는다.** 같은 프로파일 안에서의 A/B 비교(대조군 + ABBA)는
여전히 유효하다. 다만 "배포 바이너리 기준선"으로 인용해서는 안 된다.
**절대값은 6–7 % 비관적**이고, **배율(4.23×, 104×, 50.6× 등)은 프로파일과 무관하게 유효**하다.

---

## 2. 조사 1 — 외부 산업 기술 (§5)

조사 범위: ECS/물리·공간 검색/병렬 실행·동시성/네트워크·I/O/저장/메모리·CPU/컴파일러·압축/분산 게임 서버.

### 2.1 Soulshale 이 이미 하고 있는 것 (재구현 금지)

| 이미 적용됨 | 근거 |
|---|---|
| 코어 엔티티 데이터 SoA (`CoreColumns`) | `soulshale-world/src/entity/mod.rs:266+` |
| 섹션(16³) 공간 인덱스 + SoA 박스 + 8-lane 수동 벡터화 | `soulshale-world/src/entity/sections.rs:52-59, 104` |
| 경로 탐색 스탬프 기반 open addressing + 1 MiB `WorldCache` | `soulshale-game/src/mob/path.rs:321-343, 488-507` |
| 네트워크: 틱당 write 1회(패킷 배칭 완료) | `soulshale-net/src/outbound.rs:1-6` |
| 네트워크 압축: libdeflate + 레벨 자동 조절 | `soulshale-net/src/compression.rs:16-18` |
| 청크 비트 저장: 매직 나눗셈 + 컴파일타임 분기 + prefetch | `soulshale-chunk/src/bits.rs` |
| 저장: region file + 백그라운드 writer | `soulshale-storage/src/region.rs`, `writer.rs` |
| 할당기: musl 은 mimalloc 기본 | `crates/soulshale/Cargo.toml:25-36` |
| 의존성: `arc-swap`, `bumpalo` 사용 중, `rayon` **없음** | `Cargo.toml:56-90` |

### 2.2 선별한 후보 (기대 이득 / 위험)

| 순위 | 후보 | 기대 이득 | 위험 | 반드시 먼저 측정할 것 |
|---|---|---|---|---|
| 1 | **빌드 프로필**: `release` 가 이미 fat LTO + CGU 1. 여기에 **PGO** 추가 | 10 %+ (문헌) | 낮음 | §1 의 A/B. PGO 프로파일은 **실제 플레이 부하**로 수집(부트스트랩 금지) |
| 2 | **`MobData` 핫/콜드 분할** (1856 B AoS → 핫 SoA + 콜드 `Box`) | 10–40 % (문헌 추정, **미검증**) | 중간 | mob 틱의 캐시 미스. `perf` 없음 → 틱 시간으로 간접 측정 |
| 3 | 위치/속도 SIMD 일괄 갱신 | 5–15 % (문헌) | 중간 | 스칼라 경로와 **비트 동일** 결과 |
| 4 | 브레인 AI 변경 감지 | 1.3–3.6× → 1.0× | 중간 | **먼저**: 브레인 틱이 "변경 안 된 노드"를 재평가하는 비율 |
| 5 | 저널 group commit (라인별 `sync_data()` → 배치 fsync) | 틱 지연 직접 영향 | 중간 | 초당 `sync_data` 호출 횟수 |
| 6 | 할당률 감소 (소형 `Vec` 재사용) | ~1 %/100만 명령당 10회 감소 | 낮음 | hot allocation site 목록 |
| 7 | `std::sync::Mutex` → `parking_lot` | ~1.6 % (2.5 µs 틱 기준) | 낮음 | 실제 락 호출 횟수 |
| 8 | `WorldCache` 128 → 256/512 섹션 | 히트율 상승 | 낮음 | 캐시 히트율 |

### 2.3 명시적으로 기각한 것 (근거 포함)

| 기각 | 근거 |
|---|---|
| **Rayon 도입** | `join` 오버헤드 15–20 ns 는 2.5–3.1 µs 작업의 0.5–0.8 %에 불과하다. **작업 크기가 아니라 공유 상태가 병목**이다. µs 규모 총 작업에서는 스레드 증가가 역효과(32 스레드에서 baseline 대비 ~60× 느림)라는 실측도 있다. |
| **DPDK / AF_XDP** | 마인크래프트 패킷률은 일반 소켓 능력(300–600k pps/core)의 두 자릿수 아래. NIC 언바인딩·hugepage·IOMMU 요구. |
| **io_uring / Monoio** | 이미 배칭 완료. Tokio→Monoio 의 5.7× 차이는 io_uring 이 아니라 스케줄러 구조(thread-per-core)에서 나왔다. HTTP 벤치 수치를 전환하면 안 된다. |
| **동적 AABB 트리** (Box2D/Rapier) | 전제("mostly static")가 성립하지 않는다. 몹은 매 틱 움직인다. 정적 대상(블록·POI)은 이미 청크/섹션 구조. |
| **JPS / 계층 경로 탐색** | 실측 방문 노드 ~4.7개로 이미 작다. 마인크래프트는 3D 이고 JPS 의 대칭성 제거 가정과 맞지 않는다. |
| **RocksDB / LMDB** | Vanilla region 형식과 호환해야 하므로 부적합. 남은 여지는 "어떤 DB"가 아니라 "fsync 을 언제". |
| **mimalloc 강제 적용** | 동일 스레드 churn 에서 glibc 보다 **느릴 수 있다**(1.25 s vs 1.05 s 실측). 먼저 할당률을 줄이고 나서 A/B. |

---

## 3. 조사 2 — 마인크래프트 서버 엔진 (§4)

조사 대상: Rust 엔진 12종(Horizon, Pumpkin, SteelMC, Hyperion, tuff, FerrumC, temper, RustMC,
basalt, Sunrise 등) · Java 포크 8종(Paper, Folia, Moonrise, Pufferfish, Leaf, Canvas, DivineMC,
ShreddedPaper, Luminol) · 최적화 모드 4종(Lithium, C2ME, ModernFix, Moonrise).

### 3.1 라이선스 경계

| 라이선스 | 프로젝트 | Soulshale(Apache-2.0) 에서 |
|---|---|---|
| **GPL-3.0** | Paper, Folia, Moonrise, Pufferfish, Canvas, DivineMC, ShreddedPaper, Pumpkin, Luminol | **코드 복사 불가. 설계·알고리즘 원리만.** |
| **AGPL-3.0** | SteelMC, tuff | **코드 복사 불가.** |
| MIT | Horizon, FerrumC | 코드 참조 가능 |
| Apache-2.0 | Hyperion, RustMC, basalt | 코드 참조 가능 |
| LGPL-3.0 | Lithium | 개념 차용이 현실적 |
| 혼합(MIT 중심) | Leaf | 패치별 확인 필요 |

### 3.2 가장 중요한 발견 — "보조 스레드 이득 0"의 원인과 해법

`worklog/11` 은 헬퍼 스레드 0/1/2/4/7 에서 이득 0 을 측정했다. 조사 결과 **이것은 버그가 아니라
병렬화 대상 선택의 문제**임을 뒷받침하는 근거가 여러 출처에서 나온다.

**Horizon (`tick="vanilla"`, MIT)** — 바닐라 난수열을 보존하면서 병렬화하는 **유일하게 확인된 경로**:

> "Per-entity pure work, run ahead in parallel, committed in order. Pathfinding (PathFinder over a
> read-only snapshot of the level), sensor scans (nearest player, nearest item, line of sight),
> collision shape gathering for Entity.move, and brain sensors run on all cores at the start of the
> entity phase. **None of this draws a random number, and an entity's own draws use its own random
> (Entity.random), so no level draw moves.** The serial entity loop then uses each result if nothing
> it read changed since. It checks the blocks and entities in the result's read set against a
> per-section change counter, and recomputes in place when they did."

핵심 4요소:
1. **난수를 뽑지 않는 순수 작업만** 병렬화한다 → 레벨 난수열이 보존된다.
2. 읽기 전용 스냅샷 위에서 계산한다.
3. 직렬 엔티티 루프가 **in order 로 커밋**한다.
4. **per-section change counter** 로 read set 을 검증하고, 바뀌었으면 그 자리에서 재계산한다.
   이동도 경로탐색도 하지 않는 몹(대다수)은 재계산 없이 커밋된다.

**RNG 호환의 세 갈래**:

| 접근 | 사례 | 바닐라 난수열 |
|---|---|---|
| thread-local RNG 로 대체 | Folia `ThreadLocalRandomSource`, Pumpkin `rand::rng()` | **파괴** |
| 엔티티별 난수 유지 + 순수 작업만 선행 병렬 | **Horizon `tick="vanilla"`** | **보존** |
| 선택형 되돌리기 | Paper `entity-random-source: SHARED\|VANILLA`, Luminol "원판 난수원" | 선택 |

→ Soulshale 의 제약("바닐라 난수열을 유지하는 한 엔티티 틱은 직렬")을 깨지 않고 병렬화하는
확인된 경로는 **Horizon 방식뿐**이다.

### 3.3 선별한 후보

| 순위 | 후보 | 기대 이득 | 위험 | 근거 |
|---|---|---|---|---|
| 1 | **Horizon 식 엔티티 순수 작업 선행 병렬 + per-section change counter** | 최대 — `worklog/12` 의 87 % 미배분 구간을 겨냥 | 중~상 — `&mut Entities` 단일 저장소, 읽기 전용 스냅샷 선행 필요 | Horizon 100봇 p99 108 ms vs Pumpkin 231 ms |
| 2 | **Luminol 식 센서·타겟 선택기 스로틀** (10틱/20틱) | 중 — 주기 8배에서 이미 −11 % 확인 | 낮음 — 난수 미소비 | `worklog/12` |
| 3 | Horizon 식 랜덤 틱 청크 단위 배치 읽기 | 중 — 랜덤 틱이 틱 스레드의 7–10 % | 낮음 — 추첨 순서 유지 | Horizon |
| 4 | Lithium 식 엔티티 섹션 좌표 직접 순회 + `MemoryModificationCounter` | 중 | 중 | Lithium (LGPL) |
| 5 | **Horizon 검증 방법론**: 직렬 스위치 + 매 틱 레벨 digest 비교(블록·엔티티 위치·NBT·**난수 상태**) | 직접 이득 0, **리스크 감소 1위** | 0 | Horizon `HORIZON_SERIAL_TICK` |
| 6 | DivineMC 식 Parallel Sensor Phase | 중 | 중~상 | DivineMC (RCT 와 함께 −58.9 %, 단독 수치 미발행) |
| 7 | Paper/Moonrise 식 팔레트 (배열 identity lookup + readout 캐시) | 소~중 — Soulshale 은 이미 비트 레벨 최적화 | 중 | PR #14367, `f759838b` |

### 3.4 명시적으로 보류한 것

| 보류 | 근거 |
|---|---|
| **Pumpkin Entity Islands** | Pumpkin 자체가 PR #4092 에서 "아일랜드 기반 수정은 비용이 너무 커서 폐기했다"고 언급. 아일랜드 단위 microbenchmark **미공개**. |
| **DivineMC RCT** (8×8 4색 타일) | 4스레드에서 −61.2 % 이지만 **8·12스레드는 4스레드보다 느렸다**. 리전 소유권 선행 필요. |
| **Folia 리전 스레딩** | 바닐라 정확성 포기. 기본 호환 프로필 채택 불가. 설계 참고만. |
| **tuff Exactly-once 소유권** | AGPL. 성능 이득이 아니라 정확성 작업("no measurable regression"). 소유권 분할 설계의 선행 해법으로만. |

### 3.5 측정 방법론 — 두 조사가 공통으로 강조한 것

`tuff` 문서 스스로의 경고:
> "tuff's lead comes from spreading the tick across cores, not from doing less work per core:
> on the village at simulation distance 32 it runs 4.2x the tick rate using about 4.8 cores
> against vanilla's 1, and **per core it is slightly slower**."

그리고 tuff 는 자신의 벤치마크에서 엔티티 수가 바닐라와 다르다(540 vs 810)고 명시한다.
**비교 대상을 만들 때 반드시 상태 해시로 정합성을 확인해야 한다.**

Horizon 의 검증 원칙:
> "이 비교를 통과하지 못하는 위상은 `tick="vanilla"` 에 반영하지 않는다."

---

## 4. 조사에서 확인하지 못한 것 (정직 고지)

1. **Soulshale 하드웨어에서의 실측이 전혀 없다.** 모든 외부 수치는 다른 하드웨어(EPYC 9555P,
   c4-standard-16, Ryzen 7700X, M5 등)에서 나왔다. 방향은 신뢰하되 절대값은 아니다.
2. **Cox et al. (EG CGVC 2025) 은 테스트 하드웨어를 공개하지 않았다.** 절대 ms 는 방향으로만 사용.
3. **AoS/SoA 3.0–5.6× 수치는 48 B 구조체 기준**이다. `MobData` 1856 B 에서는 이득이 더 클 것으로
   **추정**되지만 직접 측정하지 않았다.
4. **Horizon 원저장소 raw 경로가 404** 였다. 미러(`unitycoder/mc-rust`)에서 문서를 읽었고
   동일 프로젝트로 판단했으나 **canonical URL 미확정**.
5. **Luminol LICENSE.md 를 직접 확인하지 못했다.** GPL-3.0 은 계보 기준 추정.
6. **Golem** — Rust 마인크래프트 서버로 확인되지 않았다. 공식 저장소 특정 불가.
7. **Sunrise** — 공개 벤치마크는 클라이언트 FPS 뿐, 서버 MSPT 수치 미발행.
8. **Folia / Lithium / Pufferfish / Leaf / Canvas / ShreddedPaper / C2ME / ModernFix 자체** —
   공식 1차 소스에 통합 실측 수치가 없거나 미발행. 알고리즘은 재구현 가능하나 이득 수치는 "측정 없음".
9. **Pumpkin Entity Islands 의 아일랜드 단위 microbenchmark 미공개.**

---

## 5. 다음 단계

1. **§1 의 `release` 프로파일 A/B** — 모든 후속 측정의 기준선을 바로잡는다. 최우선.
2. **`scale_bench` 로 플레이어 밀집 시나리오 측정** — `worklog/11` 의 "이득 0"이 몹 전용
   시나리오의 산물인지, 플레이어·네트워크·트래커 경로에서도 그런지 확인.
3. **내장 프로파일러로 틱 단계별 비용 배분** — 87 % 미배분 구간을 좁힌다.
4. 위 결과로 §3.3 순위 1 의 착수 여부를 결정한다. **"동시에 실행해도 안전한 tick 작업 목록"이
   비어 있으면 영역화·병렬화는 이득이 없다.**

---

## 6. 출처

조사 1(외부 산업)의 출처 98개와 조사 2(마인크래프트 엔진)의 출처 60여 개는 두 `explore` 에이전트
보고서 전문(이번 세션의 도구 출력)에 URL 과 함께 남아 있다. 주요 것만 여기 옮긴다.

**조사 1 — 직접 열람**
- https://diglib.eg.org/server/api/core/bitstreams/766b72a4-70ae-4e8e-935b-949d589ed962/content — Cox et al., EG CGVC 2025
- https://nnethercote.github.io/perf-book/print.html — The Rust Performance Book
- https://github.com/judofyr/spice/blob/main/bench/README.md — Rayon `join` 오버헤드
- https://raw.githubusercontent.com/inikep/lzbench/master/README.md — lzbench 2.4
- https://arxiv.org/html/1807.06735 — BOLT
- https://pure.uva.nl/ws/files/1986931/25735_Sloot15Paralleldiscrete.pdf — PDES Local Causality Constraint

**조사 2 — 직접 열람**
- https://raw.githubusercontent.com/unitycoder/mc-rust/main/docs/server-next.md — Horizon 설계 문서(478줄 전문)
- https://docs.papermc.io/folia/reference/region-logic/ — Folia 리전 불변식
- https://raw.githubusercontent.com/PaperMC/Folia/ver/26.3.x/folia-server/minecraft-patches/features/0001-Region-Threading-Base.patch
- https://github.com/PaperMC/Paper/pull/8177 — Moonrise 청크 시스템
- https://github.com/PaperMC/Paper/pull/14367 — FastHashMapPalette
- https://raw.githubusercontent.com/Pumpkin-MC/Pumpkin/main/crates/pumpkin-core/src/world/entity_islands.rs
- https://bxteam.org/divinemc/docs/divinemc/benchmarks — DivineMC 벤치마크
- https://steelmc.dev/reference/benchmarks/ — SteelMC 청크 생성
- https://tuff.bforward.me/docs/performance — tuff 멀티코어 틱
- https://tuff.bforward.me/blog/move-only-block-ownership — tuff 소유권 토큰
- https://raw.githubusercontent.com/Baka-Sky/LightingLuminol-Fork/26.2/README.md — Luminol 계열 기능표
- https://github.com/CaffeineMC/lithium/wiki — Lithium
