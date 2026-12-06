# 28. §4 조사 — 마인크래프트 서버 엔진·포크·최적화 프로젝트

날짜: 2026-12-07
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §4(마인크래프트 서버 최적화 기술 광범위 연구), §12(라이선스·출처 관리), §13(기록)

---

## 0. 이 문서의 성격과 한계

`worklog/16` 은 Folia·Lithium 을 문서 수준으로, Leaf 패치 URL 하나만 기록하고 있었다. 이 문서는
목표 §4 의 필수 목록을 **실제 저장소·라이선스 원문·소스 파일·공개 벤치마크**까지 확인한 기록으로
채운다.

**읽는 법:**

- 모든 수치는 **해당 프로젝트가 공개한 것이며 우리 엔진에서 재measured 것이 아니다.** 하드웨어가
  서로 다르고(SteelMC 9950X, DivineMC 9950X3D, tuff 13900HK 호스트 VM, Horizon M4 Pro) 워크로드도
  다르다. **방향만 참고하고 절대값으로 비교하지 않는다.**
- "측정 없음"은 그 프로젝트가 통합 실측 수치를 공개하지 않았다는 뜻이다.
- 판정 축: **(A)** 그대로 이식 / **(B)** 원리만 가져와 독자 구현 / **(C)** 불채택.
- `CONTRIBUTING.md:95-98` 의 규칙 — GPL 패밀리(Paper, Spigot, Folia 등) 코드는 복사 금지, 아이디어와
  공개 프로토콜 설명은 허용 — 에 따라 **GPL/AGPL 프로젝트는 전부 (B) 로만 판정**한다.
- 이 문서의 확인은 조사 에이전트가 1차 출처를 열어 본 결과이며, **우리 쪽에서 다시 검증하지 않은
  항목은 §6 에 그대로 남긴다.**

---

## 1. 서버 엔진·포크 계열

### 1.1 Pumpkin — 도달 범위 기반 엔티티 아일랜드

- URL: https://github.com/Pumpkin-MC/Pumpkin
- 라이선스: **GPL-3.0**
- 확인한 소스: `crates/pumpkin-core/src/world/entity_islands.rs`

기술:

1. **도달 범위(reach) 기반 아일랜드 분할** — 엔티티별 `TickReach`(body / entities / players /
   block_reads / block_writes / global / links)를 계산해 상호작용 가능한 집합을 유도한다.
2. **밀도 적응형 `Grid` 공간 해시** — `CELL_SIZE=16.0`, `SMALL_CELL_SIZE=4.0`,
   `MIN_COLUMN_DENSITY=32`. 열 밀도가 높으면 16 → 4 단위로 세분화한다.
3. **`DisjointSets`(union-find) + path compression** — 연결 요소가 곧 아일랜드. 루트를 항상 낮은
   인덱스로 유지해 union 순서와 무관하게 같은 분할을 얻는다.
4. **`PlanningBudget` 폴백** — `MAX_PLANNING_WORK=262_144` 초과 시 `None` 을 반환하고 **직렬
   처리**한다. `MAX_CONTACT_SECTIONS=64`, `MAX_CONTACT_BLOCKS=4096`.
5. **작업량 기반 스케줄 휴리스틱** — `MIN_PARALLEL_ENTITIES=16` 미만이면 분할하지 않는다.
   `SERIAL_PROBE_INTERVAL=20`틱마다 재계획하고, `PARALLEL_SHARE_DIVISOR=4`(최대 아일랜드가 3/4 를
   넘으면 직렬을 선호).
6. **`prune_block_writes`** — 접촉 콜백만으로 블록을 바꾸는 엔티티를 write 집합에서 제거한다.
7. **`changes_on_contact` 명시 목록** — 압력판, 감지레일, 트리프와이어, 레드스톤/딥슬레이트 광석,
   큰 드립리프, 터틀 에그, 분설, 스컬크 위치추적기, 수련, 농지, 네더/엔드 포털.
8. **`plugins_observe_entity_ticks`** — 플러그인이 관찰 가능한 이벤트를 내면 그 구간을 직렬화한다.

정확성: 바닐라와 같은 결과를 목표로 하지만 `global` 도달 엔티티와 플러그인 관찰 가능 이벤트는
직렬화한다. `audited_reach()` 가 있는 엔티티는 자기 모션만 반영하고, **미감사 엔티티는 보수적
반경(속도 + FOLLOW_RANGE + 종별 반경)을 쓰므로 결과가 달라질 수 있다.**

성능: **아일랜드 단위 마이크로벤치마크 미공개.**

판정: **(B) 원리만 차용 — 후보 2위.** 우리 엔진은 `soulshale-world/src/entity/sections.rs:208`
`SectionIndex` 를 이미 갖고 있어 분할의 기반 자료구조는 있다. 다만 GPL-3.0 이므로 코드 복사는
불가하고, **아일랜드 분할 자체의 측정 근거가 없으므로 착수 전에 우리 쪽 벤치를 먼저 잡아야 한다.**

> **`worklog/16:182` 정정 필요**: "Pumpkin 이 PR #4092 에서 아일랜드 기반 수정을 비용이 너무 커서
> 폐기했다"는 서술은 현행 master 와 어긋난다. 현행 `entity_islands.rs` 는 union-find·예산 폴백·
> 단위 시험(`partition_matches_pairwise_connected_components`,
> `a_global_entity_serializes_the_tick`,
> `large_follow_ranges_exhaust_planning_without_changing_attributes`)까지 갖춘 **완전 구현**이다.
> PR #4092 자체는 확인하지 못했다.

### 1.2 SteelMC — Rust 엔진 + 공식 벤치마크

- URL: https://github.com/Steel-Foundation/SteelMC · 벤치: https://steelmc.dev/reference/benchmarks/
- 라이선스: **AGPL-3.0-or-later**

기술:

1. 크레이트 분리 — `steel-core`/`-crypto`/`-flint`/`-login`/`-math`/`-protocol`/`-registry`/
   `-utils`/`-worldgen`/`steel`.
2. **틱 분리 원칙** — "Gameplay updates remain synchronous, while chunk generation, lighting,
   packet processing, and chunk sending can run outside the main tick"
   (https://steelmc.dev/for-developers/network/overview/).
3. 다중 스레드 청크 생성 — 30.2 코어까지 선형 확장.
4. **바닐라 패리티 스위트** — 무작위 7,500 청크(차원별 2,500)를 바닐라 참조와 블록 단위로 전부 대조.
5. 자체 프로토콜·레지스트리·암호화 계층.

공개 측정(AMD Ryzen 9 9950X 16코어/32스레드, 123.4 GiB, Arch Linux, **월드 저장 tmpfs**,
시드 8500081009970950196, `PREGEN_WINDOW_SIZE=64`, 250 ms 샘플링, 3회 콜드 런. 기준선은
Fabric 0.19.3 + API 0.155.2 + 26.2 + Chunky 1.5.3 **성능 모드 없음**, OpenJDK 25.0.4 G1GC):

| 규모 | SteelMC | Fabric | 배율 |
|---|---|---|---|
| 101×101 = 10,201 청크 | 3.95 s, 2 581.8 chunks/s, RSS 1.79 GiB, 30.2 코어 | 74.42 s, 137.2 chunks/s, 2.47 GiB, 4.4 코어 | **18.8×** (CPU초당 2.75×) |
| 301×301 = 90,601 청크 | 32.14 s, 2 818.6 chunks/s, 3.98 GiB, 29.4 코어 | 8분 37.39 s, 175.1 chunks/s, 3.35 GiB, 4.1 코어 | **16.10×** (CPU초당 2.25×) |

SteelMC 자신의 한계 명시: "this benchmark does not represent every server workload" — CPU 중심,
무플레이어, tmpfs. 또한 **엔티티 스포닝은 대부분 미구현이라 생성 작업 자체가 동일하지 않다.**

판정: **(B) 원리만 차용.** 가치 있는 것은 ①"게임플레이는 동기, 청크 생성·조명·패킷·전송은 외부
스레드"라는 분리 원칙, ②**바닐라 블록 단위 패리티 스위트**를 우리 회귀 시험으로 채택하는 것.

### 1.3 Paper (소스) — 팔레트·할당 최적화 PR

- URL: https://github.com/PaperMC/Paper · PR: https://github.com/PaperMC/Paper/pull/14367/files
- 라이선스: **GPL-3.0** (Spigot→Bukkit 상속, 일부 저자만 MIT)
- PR #14367 (jpenilla, 2026-10-08 병합, 24 커밋, +2 580/−418)

기술: `FastHashMapPalette`(해시 팔레트 교체), `PalettedContainer.updateData()` 삽입,
`ShortList`(`Short2ShortOpenHashMap`), **스레드 로컬 밀도 버퍼 할당자**, Climate RTree 파라미터
배열화, **하이트맵 접근 최적화**(열 인덱스 마커 기반 청크 접근 캐싱),
`CollisionUtil#isSpecialCollidingBlock` 캐시, `LevelChunkSectionMixin#recalcBlockCounts` 할당 감소,
`MaterialRuleContext#getDensities` 할당 감소, `(Smeared)PerlinNoise#addToVolume` 최적화.

정확성: 바닐라 결과 불변을 목표로 하는 등가 최적화. 이 PR 단독으로 게임플레이 규칙 변경은 없다.

성능: **PR 단위 실측 수치 미공개.**

판정: **(B) 원리만 차용.** 우리 엔진은 이미 `crates/soulshale-chunk/src/section.rs:78`
`PalettedContainer` 를 갖고 있어 우선순위는 낮다. 이식성이 높은 것은 **하이트맵 9비트 패킹**
(`array_idx = column_idx / 7`, `shift = (column_idx % 7) * 9`, 256열 = 37 longs)과
`updateData()` 기반 읽기 캐시.

### 1.4 Pufferfish

- URL: https://github.com/pufferfish-gg/Pufferfish (기본 브랜치 `ver/1.21`, 마지막 push 2025-12-21)
- 라이선스: **GPL-3.0**
- **패치 목록을 열람하지 못했다**(저장소 트리 API 404). 적용 기법 **확인하지 못함**.
- 성능: **측정 없음.**
- 판정: **(C) 불채택(현 시점)** — 확인된 알고리즘이 없어 근거를 구성할 수 없다. **재조사 필요.**

### 1.5 Leaf — 76+ 패치, 대부분 할당·난수 호출 감소

- URL: https://github.com/Winds-Studio/Leaf (`ver/26.3`)
- 라이선스: **혼합** — paperweight 는 MIT, 패치별 MIT/GPL-3.0/LGPL-3.0/Apache-2.0,
  **바이너리는 GPL-3.0-only**.
- 확인한 패치(`leaf-server/minecraft-patches/features/`): `0101-Petal-Async-Pathfinding`,
  `0012-Optimize-random-calls-in-chunk-ticking`, `0011-Move-random-tick-random`, `0016-SIMD-support`,
  `0052-Store-mob-counts-in-an-array`, `0053-Use-linked-map-for-entity-trackers`,
  `0074-Reduce-RandomSource-instances`, `0075`/`0076` 시야 캐시,
  `0013-Check-targeting-range-before-getting-visibility`.

정확성: `0011`/`0074` 는 **난수 호출 순서 자체를 보존**하도록 설계된 패치다. 우리 엔진의 난수열
보존 제약과 정합하므로 가치가 높다.

성능: **측정 없음.**

판정: **(B) 원리만 차용.** 패치별 라이선스가 혼합이라 **개별 패치 원문을 확인하기 전에는 채택할 수
없다.** `0011`/`0074` 를 최우선 재검토 대상으로 지정한다.

### 1.6 Canvas — Folia 리전 스레딩 + SIMD 팔레트

- URL: https://github.com/CraftCanvasMC/Canvas
- 라이선스: **GPL-3.0**
- 확인한 패치: `0004-Region-Threading.patch`(1.9 MB), `0006-Replace-Moonrise-Executor.patch`,
  `0007-Batch-Connection-Packet-Writes.patch`, `0005-Canvas-RegionizedWorldData.patch`,
  `VectorMapPalette.java` + `SIMDChecker`/`SIMDDetection`,
  `region/{RegionThreadingTickManager, RegionTickData, WorldRegionizer}.java`.
- README: **Folia 리전 스레딩 버그 80개 이상 수정**. upstream 을 Folia 가 아니라 Paper 로 전환.

성능: **측정 없음.**

판정: 리전 스레딩은 **(C) 불채택**(바닐라 정확성 포기), SIMD 팔레트는 **(B) 원리만 차용(후순)**.
"리전 스레딩 버그 80+" 는 리전화를 도입할 때의 실제 비용에 대한 경고로 유용하다.

### 1.7 DivineMC — RCT + Parallel Sensor Phase

- URL: https://github.com/BX-Team/DivineMC · https://bxteam.org/docs/divinemc/features/regionized-chunk-ticking
- 라이선스: **GPL-3.0 추정** — LICENSE 원문은 열람하지 못했다.

기술:

1. **RCT(Regionized Chunk Ticking)** — 레이아웃 프로브(한쪽 레이아웃을 잠깐 실행해 5 % 초과
   빠르면 전환). 프로브 시작 조건은 인원 변동 후 5 초 안정 또는 평균 틱 시간 30 % 이탈.
   프로브 사이 최소 15 초, 20 틱 측정 후 10 % 이상 느리면 중단, 전환 후 2 초 더 측정해 5 % 이상
   느리면 되돌린다.
2. **직렬 폴백** — 한 그룹이 틱 청크의 90 % 이상을 점유하거나 이전 틱 전체가 1 ms 미만이면 직렬.
3. **Parallel world ticking**(월드별 스레드), **Parallel sensor phase**(읽기 전용 AI 탐색을
   스레드풀).
4. Async operations — 경로탐색, 엔티티 트래커, 몹 스포닝, 조인, 청크 전송, 포털 프리로드.
5. Raytrace entity culling, 1024-bit 시드, Linear region format.
6. 리전별 틱 로그 — 100 틱마다 `tracking/<world>/region-tick-<date>.log`.

공개 측정(AMD Ryzen 9 9950X3D, MC 26.2, 5회 중앙값):

| 구성 | p50 | p99 | worst | CPU |
|---|---:|---:|---:|---:|
| Paper | 37.49 ms | 54.77 ms | 68.9 ms | 1.37 코어 |
| Purpur | 38.48 ms | — | — | — |
| DivineMC `rct` (150 플레이어 + 1 500 몹) | **15.41 ms (−58.9 %)** | **21.72 ms (−60.3 %)** | 33.4 ms | 1.78 코어 (+31.1 %) |
| DivineMC `max` | 17.17 ms (−54.2 %) | — | — | 1.60 코어 |
| DivineMC `stock` | 33.07 ms (−11.8 %) | — | — | 1.47 코어 |

8 개 활성 리전 × 4 RCT 스레드: **8.4 ms vs 21.7 ms (−61 %)**.
청크 프리젠: 87 s vs 94 s(66 049 청크, max 프로파일, CPU 15 % 적게).

판정: **(B) 원리만 차용 — 후보 3위.** 특히 ①**Parallel Sensor Phase**(읽기 전용 AI 탐색만
스레드풀)는 바닐라 난수열을 깨지 않는 성질이 중요하다. ②**프로브 기반 자동 전환 + 되돌림 + 직렬
폴백**은 리전화를 도입할 때 그대로 가져올 수 있는 안전장치 설계다.

> **`worklog/16:183` 정정 필요**: "8·12 스레드는 4 스레드보다 느렸다"는 수치는 이번 조사에서
> **재확인하지 못했다.** 공식 벤치는 8 리전 × 4 스레드 −61 % 만 제시한다.

### 1.8 ShreddedPaper — 다중 스레드 단일 서버

- URL: https://github.com/MultiPaper/ShreddedPaper
- 라이선스: **GPL-3.0**
- 기술: 틱 시 반경 내 다른 청크를 락으로 경합 방지, `thread-count`(-1 = 프로세서 수 − 1),
  `region-size`(2의 거듭제곱, 최소 8), `run-unsupported-plugins-in-sync`,
  `allow-unsupported-plugins-to-modify-chunks-via-global-scheduler`.
- 성능: **측정 없음.**
- 판정: **(B) 원리만 차용.** "청크 간 상호작용을 락으로 직렬화"는 멀티스레드 청크 IO 에서 필수
  장치로 유효하다. 다만 틱 파이프라인 병렬화보다 병렬성이 낮다.

### 1.9 Luminol — 아카이브, 라이선스 확정

- 원본 `LuminolMC/Luminol` 은 2026-07-11 아카이브 → 현행
  https://github.com/Luminol-Custom-Archived/Luminol (`dev/26.2`)
- 라이선스: **GPL-3.0** (아카이브 저장소 `LICENSE.md` 원문 확인)
- 기술: 센서·타겟 선택기 스로틀(주기적 갱신), "원판 난수원" 복원 옵션. **패치 상세는 미열람.**
- 성능: **측정 없음.**
- 판정: **(B) 원리만 차용, 신선도 낮음.** 센서·타겟 선택기 스로틀은 난수 미소비라 정확성 리스크가
  낮고, 우리 엔진에서 이미 주기 8배로 −11 %(`worklog/12`)를 확인했다.

> **`worklog/16:211` 정정**: "Luminol LICENSE.md 를 직접 확인하지 못했다"는 미확인 항목은
> **해소**되었다(GPL-3.0).

### 1.10 Folia — 리전 스레딩의 원형

- URL: https://github.com/PaperMC/Folia (`ver/26.3.x`) ·
  https://docs.papermc.io/folia/reference/region-logic/
- 라이선스: **GPL-3.0**

`ThreadedRegionizer` 4 불변식: ① 청크 홀더는 정확히 하나의 리전에 소속, ② 리전은 merge radius 내
모든 청크 위치 소유(틱 중 다른 리전과 충돌 없음), ③ 틱 중인 리전은 소유 청크를 확장할 수 없음,
④ 리전 상태는 transient/ready/ticking/dead. **리전 섹션 좌표**는 2의 거듭제곱 N×N 청크 격자
(N=16 이면 청크 255개를 1단위로 취급 → addChunk 연산 최대 255회 감소).

성능: **측정 없음.**

판정: 리전 스레딩 자체는 **(C) 불채택**. 가치 있는 부분은 **청크 소유권 불변식 4개**와 **리전 섹션
좌표** — 나중에 청크 단위 병렬 IO 를 붙일 때 소유권 규칙으로 참고할 수 있다.

---

## 2. 독립 Rust / 기타 엔진

### 2.1 Horizon — 바닐라 난수열을 보존하는 병렬화

- 설계 문서: https://raw.githubusercontent.com/unitycoder/mc-rust/main/docs/server-next.md (478 줄)
  — **canonical URL 미확정**, 미러를 사용했다.
- 라이선스: **확인하지 못함**(GitHub API `NOASSERTION`). `worklog/16:128` 의 "MIT"은 확인되지 않았다.

기술:

1. **`tick="vanilla"`(기본, exact)** — 엔티티의 순수 작업(경로탐색, 센서 스캔, 충돌 shape 수집,
   브레인 센서)을 **읽기 전용 스냅샷**에서 병렬로 선행 계산하고 **순서대로 커밋**한다.
2. **per-section change counter** — read set 을 섹션 단위 변경 카운터로 검증하고, 불일치하면 그
   자리에서 재계산한다.
3. **RNG 보존 설계** — "None of this draws a random number, and an entity's own draws use its own
   random, so no level draw moves."
4. **`tick="regions"`(opt-in)** — 청크 그룹 병렬 틱. 각 그룹이 자체 난수·엔티티 ID 범위·예약 틱
   큐를 갖는다(바닐라 난수열 **파괴**, 정직 고지).
5. **검증 방법론** — `HORIZON_SERIAL_TICK=entities,hub,...` 직렬 스위치 + 매 틱 레벨 digest 비교
   (블록 상태, 엔티티 위치/NBT, **난수 상태**). "A phase that can't pass that comparison doesn't
   ship."
6. I/O 스레드 풀(코어 2개당 1개, mio/kqueue/epoll), 플레이어당 bounded queue.
7. **`SharedFrames`** — XXH3-128 keyed hash 로 본문을 한 번 해시하고, 두 번째 발신자는 재압축
   대신 프레임을 기다린다. 청크 캐시는 블록 변경 시 프레임을 폐기한다.

공개 측정(2026-10-29, **Mac mini M4 Pro 14코어 64 GB**, 공유기 위라 "differences under about 20 %
are noise"):

| 100봇 | Horizon | Pumpkin 0.2.1 | vanilla |
|---|---:|---:|---:|
| TPS | 14.3 | 13.6 | 2.2 |
| MSPT avg | 79.2 | 78.6 | — |
| p50 | 83.8 | 73.3 | — |
| **p99** | **108** (worst 5 s 138) | 231 (worst 348) | 539 |
| CPU | 4.42 코어 | 2.54 코어 | — |
| RSS | 2 054 MB | 1 421 MB | — |
| 청크당 | 3.70 KB | 3.61 KB | — |
| 조인 p50 | 83 ms | 43 ms (max 494) | — |

idle RSS: Horizon 760–780 MB, vanilla 1 550–1 630 MB, **Pumpkin 32–35 MB**.
시작~준비: Horizon 9.2–14.1 s, vanilla 25–34 s, **Pumpkin 0.1–0.2 s**.

100봇 틱 스레드 비용 배분: 몹 AI/이동 12–19 %, 자연 스포닝 10–12 %, hub 15–22 %,
proto chunk light view 18.7 % → 0.3 %(#3815), 예약 틱 15 → 10 ms(#3834), 스포너 1.6 % → 0.5 %(#3847),
랜덤 틱 7–10 %, 유체 ~4.5 %. **"Everything above runs on one thread."**

판정: **(B) 원리만 가져와 독자 구현 — 후보 1위.** 근거: ①`worklog/11` 의 "보조 스레드 이득 0"을
직접 겨냥하는 유일한 실측 경로, ②**바닐라 난수열 보존**이라 우리 엔진의 핵심 제약과 충돌하지 않음,
③**per-section change counter** 는 우리 엔진이 이미 `crates/soulshale-chunk/src/section.rs:11`
`SectionSummary` 로 섹션 메타데이터를 갖고 있어 구현 여지가 크다, ④**digest 비교 + 직렬 스위치**는
"적용 이득 0, 리스크 감소 1위"로 그대로 채택할 수 있다. **라이선스 미확정이므로 코드 차용은 불가.**

### 2.2 RustMC

- URL: https://github.com/RustMC/RustMC · 라이선스: **Apache-2.0**
- **pre-alpha.** Java 26.3 지형 프리뷰와 로컬 디스커버리만 있고 영속 게임플레이가 없다.
- 성능: **측정 없음.** 판정: **(C) 불채택(현 시점)**. Apache-2.0 이므로 향후 감시 대상.

### 2.3 FerrumC

- URL: https://github.com/ferrumc-rs/ferrumc · 라이선스: **MIT**
- **README·소스를 열람하지 못했다.** API topics 에 `async-rust`, `concurrency`, `tokio`,
  `performance` 가 있을 뿐이다.
- 성능: **측정 없음.** 판정: **(C) 불채택(현 시점)** — MIT 이라 코드 차용은 허용되지만 적용 근거를
  구성할 기법이 확인되지 않았다. **다음 조사 최우선 재확인 대상.**

### 2.4 tuff — move-only 소유권으로 병렬 안전성 확보

- URL: https://github.com/brenfwd/tuff · https://tuff.bforward.me/docs/performance ·
  https://tuff.bforward.me/blog/move-only-block-ownership
- 라이선스: **AGPL-3.0-only**(서버), **플러그인 SDK/ABI 는 MIT**

기술:

1. **`BrokenBlock`/`HeldBlock` move-only 토큰** — `Clone` 미구현, private 생성자, `#[must_use]`,
   debug 빌드 `Drop` 에서 미착지 시 패닉. `compile_fail` doctest 3개로 복사 불가를 증명한다.
2. **`claim(pos, Remains, ClaimReason)`** — 원자적(나머지 기록 후 토큰 반환).
3. **`lift(from)`** — 아무것도 쓰지 않는 유일한 문(유령 상태), `settle_vacated` 로 정리.
4. `BlockLoot::drops/drops_at/destroyed/exploded` 가 `BlockState` 대신 `BrokenBlock` 을 값으로 받는다.
5. **`PlayerLease`** — 프로필당 1개 리스, `release()` 로 oneshot 채널 핸드오버,
   `LeaseAccess::write` 가 시퀀스 번호로 오래된 쓰기를 거부한다. **틱/패킷당 비용 0.**
6. **`EntityUuids`** — UUID 16-way sharded, `EntityClaim`/`StoredEntity` move-only 가드.
7. release 빌드 비용 — `OpCounter`/`Trail` 0 바이트, `BrokenBlock` ≤ `BlockState` + `Option<Compound>`,
   `HeldBlock` ≤ 2 × `BlockState`.

공개 측정(16-vCPU Linux VM, i9-13900HK 호스트, tuff `release-opt` vs vanilla 26.3 OpenJDK 25
`-Xms8G -Xmx8G` + Aikar G1 플래그, 동일 시드·뷰·시뮬레이션 거리·플레이어·시간, 5회 인터리브 중앙값):

| 부하 | tuff | vanilla |
|---|---|---|
| Village(1 플레이어, sim 32) | TPS 386, 틱 2.58/4.52 ms, 4.8 코어 | TPS 91.6, 10.9/12.8 ms, 1.0 코어 |
| Village(sim 10) | TPS 1019, 0.97/2.23 ms, 2.8 코어 | TPS 529, 1.88/3.17 ms, 1.1 코어 |
| Stress(50 플레이어, 1 250 몹, sim 10) | TPS 20.0(cap), 48/106 ms, 15.4 코어 | TPS 2.1, 192/254 ms, 4.0 코어 |
| Stress(sim 32) | TPS 14.2, 70/180 ms, 14.8 코어 | TPS 1.9, 196/241 ms, 3.5 코어 |

tuff 자신의 해명: "tuff's lead comes from spreading the tick across cores, not from doing less work
per core: ... **per core it is slightly slower**." 그리고 "The village run also ends with fewer
entities on tuff (about 540 vs 810), so mob behaviour is not yet an exact match."

move-only 소유권 전후 A/B(`bench-stress-mixed-50`): `ebf9a3b` 15.12 TPS / 66.1 ms / p99 151.7 ms /
2 491 MiB vs `17e9feb` 16.00 TPS / 62.4 ms / p99 136.0 ms / 2 459 MiB. "Earlier runs of main on the
same busy machine ranged from 13.5 to 15.1 TPS, so the difference is within run-to-run noise:
**no measurable regression**."

판정: **(B) 원리만 가져와 독자 구현 — 선행 해법.** 가치는 성능이 아니라 **"바닐라와 동일하게
동작하면서 병렬화 가능한 상태 표현"**이다. move-only 토큰 + 논리적 소유권 + 복사 금지의 컴파일
타임 강제는 우리 엔진의 `crates/soulshale-game/src/level/entity_storage.rs:1263` `SectionBlocks` 나
`crates/soulshale-world/src/entity/mod.rs:269` `CoreColumns` 주변에 적용해 "병렬화 시 상태 복제
방지"를 컴파일 타임에 보장할 수 있다. **성능 이득이 아니라 정확성 작업**이며, tuff 문서 자체가
"no measurable regression" 이라고 명시한다.

### 2.5 Sunrise

- URL: https://github.com/sunrise-org/sunrise
- 라이선스: **확인하지 못함**(`NOASSERTION`)
- 기술: Java 26.3 을 Rust 로 재작성, **수백 개 differential harness** 로 바닐라 대조,
  `sunrise-prepare`(사용자 본인의 Java 26.3 설치본에서 리소스 빌드, `research-lock.json` 검증,
  **Mojang 자산 자동 다운로드 없음**), 네이티브 `.smod` 모드.
- 성능: **서버 MSPT 측정 없음.**
- 판정: **(C) 불채택(현 시점)**. 다만 differential harness 방식은 §1.2 와 함께 정확성 전략 참고로
  유효하다.

### 2.6 Basalt

- URL: https://github.com/basalt-mc/basalt · 라이선스: **Apache-2.0**
- 기술: "from scratch in Rust, no wrappers, no JVM, no legacy code", 180+ Play-state 패킷,
  **자체 NBT 구현**(프로토콜 서브셋 튜닝), 6 stars, 최근 커밋 2026-04.
- 성능: **측정 없음.** 판정: **(B) 참고.** 자체 NBT 구현(프로토콜에 필요한 필드만 파싱)은 NBT 파싱
  비용을 낮추는 일반적 기법으로 참고 가치가 있다. 규모가 작아 실측 근거는 없다.

### 2.7 Temper

- URL: https://github.com/temper-mc/temper (`dev`) · 라이선스: **GPL-3.0**
- 기술: Minecraft 26.2 Rust 서버, **ECS 아키텍처**(Pumpkin 과 다른 접근), decompiled 자료 미사용,
  **FerrumC 의 유지 포크**(관리 분쟁 후), 118 stars.
- 성능: **측정 없음.** 판정: **(B) 참고.** ECS 는 Pumpkin 아일랜드 분할과 대비되는 대안 아키텍처.
  우리 엔진은 이미 `crates/soulshale-game/src/entities.rs:147` `Entities` 와 SoA `CoreColumns` 를
  갖고 있어 ECS 전환은 범위가 크다.

### 2.8 Golem — Rust 가 아니다

- URL: https://github.com/golem-mc/golem · 라이선스: **MIT**
- **Go 로 작성된 Java Edition 서버 + Bukkit 스타일 플러그인.** Rust 엔진이 아니다.
- 성능: **측정 없음.** 판정: **(C) 불채택.**

> **`worklog/16:212` 정정**: "Golem — Rust 서버로 확인되지 않았다"는 항목은 **"Go 로 작성된
> 서버로 확인됨"** 으로 갱신한다.

### 2.9 Hyperion

- URL: https://github.com/hyperion-mc/hyperion · 라이선스: **Apache-2.0**
- Rust flecs ECS 사용. Pumpkin 아일랜드와 대비되는 대안. 판정: **(B) 참고.**

---

## 3. 성능 최적화 모드·계층

### 3.1 Lithium — 가장 체계적인 비바닐라 차이 목록

- URL: https://github.com/CaffeineMC/lithium (`develop`) · 라이선스: **LGPL-3.0**
- 확인한 설정: `lithium-fabric-mixin-config.md` (설정 100+ 개)

기술(발췌):

- `mixin.ai.poi` — 더 빠른 POI 탐색. `mixin.ai.non_poi_block_search` 는 maybeHas 로 조기 종료.
- `mixin.ai.poi.fast_portals` — **비바닐라**: 포털 POI 일부의 청크 접근 생략.
- `mixin.ai.sensor.replace_streams` / `mixin.ai.task.replace_streams` — Stream 코드를 반복으로 교체.
- `mixin.ai.task.launch`(running/runnable 추적), `mixin.ai.task.memory_changes`(AI 메모리 변경 추적).
- `mixin.collections.*` — fastutil 해시맵으로 교체: attributes, block_entity_tickers, brain,
  poi_types, entity_by_type, mob_spawning, entity_filtering, entity_ticking, chunk_tickets.
- `mixin.alloc.*` — nbt, entity_tracker(`IdentityHashSet` → fastutil set), enum_values
  (`Enum#values()` 배열 복사 회피), chunk_random, entity_iteration, composter, explosion_behavior.
- `mixin.shapes.*` — blockstate_cache, optimized_matching, precompute_shape_arrays, shape_merging,
  specialized_shapes.
- `mixin.world.block_entity_ticking.sleeping.*` — BlockEntity 수면.
- `mixin.util.block_tracking` — 청크 섹션의 특정 블록 카운트 + 청킹 섹션 리스너 통지.
- `mixin.world.tick_scheduler` — 빠른 틱 컬렉션 + **예약 틱을 정수에 패킹**.
- `mixin.world.combined_heightmap_update` — 4 개 바닐라 하이트맵을 통합 블록 검색으로 갱신.
- `mixin.math.sine_lut`(사인 테이블 축소), `mixin.math.fast_blockpos`.
- **`mixin.minimal_nonvanilla.*`** — 게임플레이에 영향이 없어야 하는 수준의 허용 편차.
- `mixin.experimental` / `mixin.debug` / `mixin.compat.worldedit` — **기본 false**.

정확성: **차이가 있는 항목이 명시적으로 분리**되어 있다. `experimental` 이 기본 false 인 것은 차이
항목을 안전하게 격리하는 설계다.

성능: **측정 없음.**

판정: **(B) 원리만 차용 — 후보 4위.** 이식성이 가장 높은 세 가지: ①`mixin.world.tick_scheduler` 의
예약 틱 정수 패킹, ②`mixin.ai.task.memory_changes` 의 AI 메모리 변경 추적(Horizon 의 per-section
change counter 와 같은 계열), ③`mixin.util.block_tracking` 의 섹션 단위 블록 카운트(우리 엔진
`SectionSummary` 에 이미 대응 개념이 있다). **차이 항목은 반드시 기본 off 로 격리**하는 운영 규칙을
함께 채택한다.

### 3.2 C2ME

- URL: https://github.com/RelativityMC/C2ME-fabric (`dev/26.3.0`)
- 라이선스: **LGPL-3.0-only** — 단 `c2me-opts-accel-opencl/` 은 **All Rights Reserved**

기술: 모듈 구조 — `c2me-base`, `c2me-notickvd`, `c2me-client-uncapvd`,
`c2me-fixes-{chunkio,general-threading,worldgen-threading,worldgen-vanilla-bugs}`,
`c2me-opts-{accel-opencl,allocs,chunkio,dfc,math,natives-math,scheduling,src}`,
`c2me-opts-worldgen-{biome-cache,general,vanilla}`,
`c2me-rewrites-{chunk-serializer,chunk-system,chunkio}`, `c2me-threading-lighting`,
`c2me-server-utils`, `FlowSched`(별도 저장소). **`CheckedThreadLocalRandom`** 는 월드 난수 UB 를
감지한다. 빌드는 JDK 25+, Clang 22+, CMake, GNU Make 가 필요하다.

정확성: `CheckedThreadLocalRandom` 은 **바닐라의 월드 난수 비결정성 자체를 감지·고치는 방향**이라
바닐라 난수열을 보존하려는 우리 목표와 방향이 반대다. `worldgen-vanilla-bugs` 는 바닐라 버그 수정이
라 결과가 다르다.

성능: **측정 없음.**

판정: **(B) 원리만 차용(부분).** OpenCL 네이티브 가속은 Rust 엔진에 곧바로 이식할 수 없다. 가치
있는 부분은 `worldgen-threading` 의 스레드 분할 구조, `rewrites-chunk-serializer`, `biome-cache`.

> **`worklog/16` 라이선스 경계표 정정 필요**: C2ME 는 GPL 계열이 아니라 **LGPL-3.0-only** 다.
> "GPL 패밀리 코드 복사 불가" 분류에서 재검토 대상이다(`accel-opencl` 은 ARR 이므로 제외).

### 3.3 ModernFix — 팔레트/블록 상태 자료구조

- URL: https://github.com/embeddedt/ModernFix (`1.20`) · 라이선스: **LGPL-3.0**
- 확인한 소스: `blockstate/FakeStateMap.java`

기술:

1. 바닐라 `Map<Map<Property<?>, Comparable<?>>, S>` 를 **배열 기반 fake map** 으로 대체
   (`keys[]`/`values[]` + `usedSlots`).
2. `getFastLookup()` 이 lazy 로 `Object2ObjectOpenHashMap` 을 빌드한 뒤 O(1) 조회.
3. `put()` 은 fastLookup 빌드 후 `IllegalStateException` — 비효율적 경로 조기 검출.
4. `remove()` 는 `UnsupportedOperationException` 으로 **의도적으로 차단**.
   "Intentionally throws on methods that would be inefficient so that we know if an incompatible
   mod is present."

정확성: 이 최적화는 "블록 상태 맵이 생성 후 불변"이라는 가정에 의존하며, 그 전제가 깨지면 예외로
드러난다. **우리 엔진도 같은 전제를 명시적으로 검증해야 한다.**

성능: **측정 없음.**

판정: **(B) 원리만 차용.** 이식성이 가장 높은 항목: ①`keys[]`/`values[]` + `usedSlots` 배열 기반
맵, ②lazy fast map 으로 읽기 O(1) — Rust 로는 정렬 배열 + 바이너리 서치 또는
`Box<[(PropertyId, u16)]>` 로 구현할 수 있다, ③"변경 후 금지 API 가 조기 실패한다"는 설계는 tuff 의
move-only 토큰과 같은 철학이다.

### 3.4 Moonrise — 청크 시스템 계층 분리

- URL: https://github.com/Tuinity/Moonrise (`mc/26.3`) · 라이선스: **GPL-3.0**
- 확인한 구조: `src/main/java/ca/spottedleaf/moonrise/patches/chunk_system/` 가 **14 개 하위
  패키지**로 분리 — `entity/`, `io/`, `level/`, `player/`, `queue/`, `scheduling/`, `server/`,
  `status/`, `storage/`, `ticket/`, `ticks/`, `util/`, `world/`,
  `ChunkSystemConverters.java`, `MoonriseChunkLoadCounter.java`.

성능: **측정 없음** — Paper 가 변경을 흡수하는 구조라 자체 벤치가 없다.

판정: **(B) 원리만 차용 — 후보 7위.** 가장 가치 있는 것은 ①14 개 관심사 분리 구조, ②Paper
PR #14367 의 팔레트 최적화가 Moonrise 코드를 대상으로 작성되었다는 사실(§1.3 의 기법이 실제로
리팩터링된 코드 위에 적용되었다).

---

## 4. 적용 후보 요약

| 후보 | 대상 | 근거 | 라이선스 | 판정 |
|---|---|---|---|---|
| Horizon 방식 엔티티 순수 작업 선행 병렬 + per-section change counter | 몹 AI/경로탐색/센서/충돌 shape | 100봇 p99 108 ms vs Pumpkin 231 ms. 우리 `worklog/11` 을 겨냥하는 유일한 실측 경로. 난수 미소비 | 미확정 | **B — 1위** |
| Horizon 검증 방법론(digest 비교 + 직렬 스위치) | 시험/검증 | 이득 0, 리스크 감소. 블록·엔티티 위치/NBT·**난수 상태** 비교 | 미확정 | **B — 검증 채택** |
| Pumpkin 엔티티 아일랜드(reach + union-find + 밀도 적응 그리드 + 예산 폴백) | 엔티티 AI | Rust 구현 존재. **단위 벤치 미공개** | GPL-3.0 | **B — 2위** |
| DivineMC Parallel Sensor Phase | AI 센서/타겟 탐색 | RCT 와 함께 p50 −58.9 %, p99 −60.3 %. 읽기 전용이라 난수열 비파괴 | GPL-3.0(추정) | **B — 3위** |
| DivineMC 프로브 기반 자동 전환 + 직렬 폴백 + 리전 틱 로그 | 향후 리전화 안전장치 | 전환·중단(10 %)·되돌림(5 %)·90 % 점유 시 직렬이 모두 명시됨 | GPL-3.0(추정) | **B** |
| Luminol 센서·타겟 선택기 스로틀 | AI 센서 | 우리 엔진에서 이미 −11 %(`worklog/12`). 난수 미소비 | GPL-3.0(확인) | **B** |
| Lithium `ai.task.memory_changes` | AI 메모리 | Horizon change counter 와 같은 계열 | LGPL-3.0 | **B** |
| Lithium `world.tick_scheduler` 예약 틱 정수 패킹 | 예약 틱 | Horizon 100봇 기준 예약 틱 15 → 10 ms | LGPL-3.0 | **B** |
| Lithium `util.block_tracking` 섹션 블록 카운트 | 청크 섹션 | 우리 `SectionSummary` 와 대응 | LGPL-3.0 | **B** |
| Lithium `minimal_nonvanilla` / `experimental` 격리 규칙 | 전역 | 비바닐라 차이를 기본 off 로 격리 | LGPL-3.0 | **B(규칙)** |
| ModernFix 배열 기반 fake map + lazy fast map | 블록 상태 맵 | 읽기 O(1), 불변 전제를 예외로 드러냄 | LGPL-3.0 | **B** |
| Moonrise 청크 시스템 14 개 관심사 분리 | 아키텍처 | 리전 스레딩과 독립적으로 IO/스토리지/티켓/스케줄링 개선 | GPL-3.0 | **B** |
| Paper PR #14367 팔레트·할당 감소 | 팔레트/월드 생성 | 하이트맵 9비트 패킹(37 longs) 이식성 높음 | GPL-3.0 | **B** |
| SteelMC 틱/생성 스레드 분리 + 바닐라 패리티 스위트 | 아키텍처/시험 | 10 201 청크에서 18.8×(2 581.8 vs 137.2 chunks/s). 패리티 스위트(7 500 청크) | AGPL-3.0-or-later | **B** |
| tuff move-only 토큰 + PlayerLease | 상태 복제 방지 | release 메모리 비용 0. "no measurable regression" — **정확성 작업** | AGPL-3.0-only(SDK MIT) | **B — 선행 해법** |
| ShreddedPaper 청크 간 락 직렬화 | 멀티스레드 청크 IO | 락 경합이 병렬 상한 | GPL-3.0 | **B** |
| Leaf `0011`/`0074` 난수 호출 순서 보존 | 랜덤 틱/청크 틱 | 난수열 유지 제약과 정합. **패치 원문 확인 필요** | 패치별 혼합(바이너리 GPL-3.0-only) | **B(검토 필요)** |
| Folia 리전 소유권 4 불변식 + 섹션 그리드 | 향후 청크 소유권 규칙 | 청크 삽입 O(255) → O(1). 바닐라 정확성 포기 | GPL-3.0 | **B 설계 참고만** |
| Canvas SIMD 팔레트 | 팔레트 | 블록 값 불변 | GPL-3.0 | **B(후순)** |
| Basalt 자체 NBT 구현 | NBT | 프로토콜 필요 필드만 파싱. 실측 없음 | Apache-2.0 | **B 참고** |
| C2ME `worldgen-threading` / `rewrites-chunk-serializer` / `biome-cache` | 월드 생성 | OpenCL 은 이식 불가, 스레드 분할 구조만 | LGPL-3.0-only(`accel-opencl` 은 ARR) | **B(부분)** |
| Hyperion flecs ECS / Temper ECS | ECS 설계 | Pumpkin 아일랜드와 대비되는 대안 | Apache-2.0 / GPL-3.0 | **B 참고** |
| Folia 리전 스레딩 / DivineMC RCT / Horizon `tick="regions"` | 틱 병렬화 | 바닐라 난수열 파괴 | GPL-3.0 / 미확정 | **C 불채택** |
| Sunrise / RustMC | — | 라이선스 미확정 / pre-alpha | 미확정 / Apache-2.0 | **C 불채택** |
| FerrumC | — | MIT 이지만 기법 미확인 | MIT | **C(재조사 필요)** |
| Pufferfish | — | 패치 상세 미열람 | GPL-3.0 | **C(재조사 필요)** |
| Golem | — | Go 로 작성 — Rust 아님 | MIT | **C 불채택** |

---

## 5. `worklog/16` 정정 목록

| 위치 | 현재 서술 | 확인 결과 |
|---|---|---|
| `:126` | "GPL-3.0: Paper, Folia, Moonrise, Pufferfish, Canvas, DivineMC, ShreddedPaper, Pumpkin, Luminol" | org 가 다르다 — Moonrise 는 `Tuinity/Moonrise`, Pufferfish 는 `pufferfish-gg`, Canvas 는 `CraftCanvasMC`, ShreddedPaper 는 `MultiPaper`, DivineMC 는 `BX-Team` |
| `:127` | "AGPL-3.0: SteelMC, tuff" | SteelMC 은 `Steel-Foundation`, tuff 는 서버 AGPL-3.0-only + SDK/ABI MIT |
| `:128` | "MIT: Horizon, FerrumC" | **Horizon 라이선스는 확인하지 못했다**(`NOASSERTION`) |
| `:131` | "혼합(MIT 중심): Leaf" | **바이너리는 GPL-3.0-only**, 패치별 혼합 |
| C2ME 항목 부재 | GPL/AGPL 로 분류되지 않음 | **LGPL-3.0-only**(`accel-opencl` 은 ARR) — LGPL 행에 추가 |
| `:182` | "Pumpkin 이 PR #4092 에서 아일랜드 기반 수정을 폐기했다" | 현행 master 는 **완전 구현**. PR #4092 자체는 미확인 |
| `:183` | "DivineMC 8·12 스레드는 4 스레드보다 느렸다" | 공식 벤치는 8 리전 × 4 스레드 −61 % 만 제시. **재확인 못함** |
| `:211` | "Luminol LICENSE.md 를 확인하지 못했다" | **해소** — GPL-3.0 |
| `:212` | "Golem — Rust 서버로 확인되지 않았다" | **Go 로 작성된 서버** |

---

## 6. 미확인 항목

1. **Sunrise 라이선스** — LICENSE 원문 미열람, API `NOASSERTION`.
2. **FerrumC 의 구체적 기법** — README·소스 미열람. MIT 이라 차용 가능성이 가장 높으므로 최우선
   재조사 대상.
3. **Pufferfish 패치 상세** — 저장소 트리 API 404(기본 브랜치 `ver/1.21`).
4. **DivineMC LICENSE 원문** — Purpur 포크 계보 기준 GPL-3.0 추정.
5. **Pumpkin PR #4092** — `worklog/16` 이 인용한 출처를 직접 확인하지 못했다.
6. **Horizon canonical URL** — 원본 raw 404, 미러 사용.
7. **Moonrise 후보의 커밋 해시 `f759838b`** — 재확인하지 못했다.
8. **자체 통합 실측이 없는 프로젝트** — Leaf, C2ME, ModernFix, Folia, Canvas, ShreddedPaper, Luminol,
   Horizon, Pufferfish, Sunrise, Basalt, Temper, RustMC, Moonrise, Paper PR #14367, Pumpkin 아일랜드.
9. **모든 외부 수치의 조건이 서로 다르다.** Horizon 은 "differences under about 20 % are noise",
   tuff 는 "per core it is slightly slower" 이고 엔티티 수가 바닐라와 다르다(540 vs 810), SteelMC 은
   엔티티 스포닝을 비활성화했다. **동일 조건 비교가 아니다.**

---

## 7. 다음 단계

1. **Horizon 방식 착수 준비** — `SectionSummary`(`crates/soulshale-chunk/src/section.rs:11`) 위에
   per-section change counter 를 두고, **digest 비교(블록·엔티티 위치/NBT·난수 상태) + 직렬
   스위치**를 먼저 설치한다. 이게 먼저여야 이후 어떤 병렬화도 검증할 수 있다.
2. **Pumpkin 엔티티 아일랜드 독자 구현** — 구조(reach 계산 → `Grid` → union-find → 예산 폴백)는
   재현 가능하지만 **단위 벤치를 먼저 잡아** "미공개" 상태를 메워야 한다.
3. **난수 미소비·읽기 전용 후보 3종 개별 검증** — DivineMC Parallel Sensor Phase, Luminol 스로틀,
   Lithium `ai.task.memory_changes`. 병렬화 전에 개별 효과만 먼저 재도 손해가 없다.
4. **문서 정정 적용** — §5 의 9 건.
5. **FerrumC·Pufferfish 재조사.**

---

## 8. 재현

이 문서의 모든 URL 과 수치는 조사 시점(2026-12-07)에 확인한 1차 출처에서 가져왔다. 우리 엔진에서
다시 측정한 것은 §1.2·§1.7·§2.1·§2.4 의 어느 것도 없다.
