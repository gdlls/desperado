# 29. §5 조사 — 외부 산업의 고성능 기술

날짜: 2026-12-07
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §5(외부 산업의 고성능 기술 및 연구 활용), §12(라이선스·출처 관리), §13(기록)

---

## 0. 이 문서의 성격과 한계

목표 §5 가 요구하는 8개 영역(ECS, 물리·공간 검색, 병렬 실행·동시성, 네트워크·I/O, 저장,
메모리·CPU, 컴파일러·압축, 분산 게임 서버)을 **1차 출처를 열어** 확인한 기록이다.

**읽는 법:**

- 모든 수치는 **해당 프로젝트가 공개한 것이며 우리 엔진에서 재measured 것이 아니다.**
  하드웨어·워크로드가 서로 다르므로 **방향만 참고하고 절대값으로 비교하지 않는다.**
- "측정 없음"은 그 출처에 수치가 없다는 뜻이고, "확인하지 못함"은 1차 출처를 열지 못했다는 뜻이다.
- 판정 축: **(A)** 그대로 이식 / **(B)** 원리만 가져와 독자 구현 / **(C)** 불채택.

### 0.1 우리 엔진의 현재 상태 (조사 전선 정리)

| 항목 | 확인된 사실 | 근거 |
|---|---|---|
| 빌드 프로파일 | `release` = fat LTO + `codegen-units = 1`, `release-fast` = LTO 없음 + CGU 16 | `soulshale/Cargo.toml` |
| 할당기 | x86-64 Linux 는 **jemalloc**(`tikv-jemallocator`), 그 외는 **mimalloc**. jemalloc 설정 `background_thread:true, dirty_decay_ms:1000, muzzy_decay_ms:0` | `crates/soulshale/src/alloc.rs:1-25` |
| 할당기 A/B | Linux x86-64 가 mimalloc → jemalloc 로 바뀐 뒤 **플레이어 접속 시 메모리 15–35 MiB 감소, 틱·청크 생성 속도 동일 이상** | `CHANGELOG.md:216-217`(#591) |
| 스레드별 해제 | `release_memory()` 가 아레나 purge, `release_thread_memory()` 가 스레드 로컬 캐시 반환(mimalloc `mi_collect`, jemalloc `thread.tcache.flush`) | `crates/soulshale/src/alloc.rs:145-175` |
| 병렬 실행 | `PhaseThreads` = `Mutex<Queue>` + `Condvar` + `VecDeque`. **rayon 미사용** | `crates/soulshale-test/src/phase_threads.rs:59-139` |
| 네트워크 | `tokio` 1 (`rt-multi-thread, net, io-util, time, sync, macros`). 리액터는 OS 이벤트 큐 기반 → **Windows = IOCP, Linux = epoll, io_uring 미사용** | `Cargo.toml`, `crates/soulshale-net/Cargo.toml`, `docs/configuration.md:89` |
| 네트워크 압축 | **libdeflater 1.26**, 레벨 자동 조절(10/9/6 의 레벨 4 대비 상대 속도 0.057/0.19/0.71) | `Cargo.toml:86`, `crates/soulshale-net/src/compression.rs:16-18` |
| 저장 | 바닐라 region 파일 + 백그라운드 writer 스레드. `RegionFile::sync()` 은 레코드 `sync_data()` → 헤더 기록 → 다시 `sync_data()` | `crates/soulshale-storage/src/region.rs:539-556` |
| 저장 압축 | zlib 은 `flate2` 의 **`zlib-rs`** 기능, Zstandard 는 `zstd` 0.13, 스레드별 zstd 컨텍스트 | `crates/soulshale-storage/src/compression.rs:77-94` |
| PGO/BOLT 인프라 | `xtask`(21 개 모듈)와 `.github/workflows` 에 **pgo/bolt 관련 코드 0건** | `xtask/src/`, grep |

### 0.2 할당량 — 조사 에이전트의 인용을 정정한다

조사 에이전트는 "틱 전체 기준 값은 19 320회 / 2 874 KiB"라고 적었는데, **이 값은
`worklog/25` 이전의 것이다.** `worklog/25` 에서 하네스 클라이언트가 틱 안에서 패킷마다 복사하던
결함을 고친 뒤, 보정된 틱 전체 값은 다음과 같다(`worklog/26`).

| 시나리오 | allocs/tick | KiB/tick |
|---|---:|---:|
| 200p / 0m | **2 166** | **764.4** |
| 200p / 200m | **3 067** | **1 138.3** |
| 32p / 1000m | 1 296 | 400.2 |
| 1p / 1000m | 680 | 219.1 |

보정된 단계별 배분(200p/200m): entity tracking **1 990.9 allocs / 456.4 KiB**, network out
1 143.8 / 370.9, player actions 412.9 / 98.6, player ticks 403.1 / 64.1, entities 275.8 / 43.3,
chunk system 147.8 / 49.6, mob spawning 17.0 / 23.1.

따라서 **entity tracking 은 할당 횟수의 64.9 %, 바이트의 40.1 %** 다. `worklog/24` 의
"55 % / 69 %"는 보정 전 값이며 `worklog/25`·`26` 이 이미 정정했다. 아래 판단은 **보정된 값**을
기준으로 한다.

병렬 오버헤드는 `worklog/27` 의 실측을 쓴다: helpers 0 → 7 에서 **같은 작업의 스레드 시간 합이
3.7–5.0 배**인데 벽 시간은 변하지 않는다. 원인은 배관이 아니라 **파트 안의 중복 작업**이다
(`deliver.rs` 의 `near_rows` 반복, entity tracking parts 6.2 배).

---

## 1. ECS 및 대규모 게임 시뮬레이션

| 기술 | 1차 출처 | 수치 | 라이선스 | 판정 |
|---|---|---|---|---|
| **Bevy** | https://bevy.org/learn/quick-start/ | 측정 없음 | MIT 또는 Apache-2.0 | **불채택** — 우리 엔진이 이미 `CoreColumns`(필드별 밀집 컬럼, SoA)와 섹션 단위 `Boxes`(좌표별 컬럼 SoA)를 보유(`crates/soulshale-world/src/entity/mod.rs:266+`, `entity/sections.rs:52-59`) |
| **EnTT** | https://raw.githubusercontent.com/skypjack/entt/master/README.md | 측정 없음 — README 가 스스로 "다른 프로젝트의 수치를 만들려 하지 않는다", "많은 벤치마크가 완전히 잘못되었다"고 경고 | 코드 MIT, 문서 CC BY 4.0 | **불채택** — C++ 헤더 전용이라 Rust 의존 추가 불가. sparse set 개념만 참고. 우리 청크/섹션 인덱스가 이미 sparse-set 계열 |
| **Unreal MassEntity** | https://dev.epicgames.com/documentation/en-us/unreal-engine/mass-entity-in-unreal-engine | 측정 없음 | 확인하지 못함(상용 EULA) | **불채택** — C++/Epic 전용. "쿼리 단위 일괄 처리" 개념만 참고 |
| **flecs / hecs / Unity DOTS** | 확인하지 못함 | — | — | **판정 불가** |
| **Sparse Set / SoA / AoSoA** | EnTT README 로 sparse set 확인 | — | — | SoA 는 우리 엔진이 이미 적용. **AoSoA 의 공개 수치와 1차 출처는 확인하지 못함** |

EnTT README 는 **Mojang 이 Minecraft 에서 EnTT 를 사용한다**고 명시한다.

---

## 2. 물리 및 공간 검색

| 기술 | 1차 출처 | 수치 | 라이선스 | 판정 |
|---|---|---|---|---|
| **Rapier** | https://rapier.rs/docs/user_guides/javascript/getting_started_js | 측정 없음 | 확인하지 못함 | **불채택** — 우리 충돌은 바닐라 AABB/블록 모양 스윕(`soulshale-game/src/mob/physics.rs`, `item_entity.rs:670-688`). Rapier 도입은 **바닐라 동작 보존을 깨는 물리 교체**이지 공간 검색만 빌려올 수 없다 |
| **Box2D v3** | https://raw.githubusercontent.com/erincatto/box2d/main/README.md | 측정 없음 | MIT | **불채택** — **2D 전용**. 다만 "island 기반 sleep", "데이터 지향 + SIMD + 플랫폼 간 결정론", snapshot/restore 라는 설계 원칙은 참고 |
| **Bullet** | 확인하지 못함 | — | — | **판정 불가** |
| **공간 해싱 / 균형 격자 / BVH / 동적 AABB 트리** | Box2D 의 island sleep, Rapier 의 scene queries 로 개념만 확인 | **broad/narrow phase 공개 수치 비교는 확인하지 못함** | — | **원리만** — 우리 엔진은 이미 청크(16³) 섹션 인덱스에 SoA 박스를 둔다. 몹이 매 틱 이동하므로 "mostly static" 가정이 성립하지 않는다 |
| **증분 공간 인덱스** | 확인하지 못함 | — | — | **판정 불가** |

**핵심 판단**: `worklog/27` §4.1 이 지목한 "파트마다 전체 격자 질의 반복"은 **실측된 병목**이다.
증분 인덱스를 도입하기보다 **질의 자체를 파티셔닝하는 쪽이 우선**이다.

---

## 3. 병렬 실행 및 동시성 제어

### 3.1 Rayon (작업 훔치기)

1차 출처: https://github.com/judofyr/spice/blob/main/bench/README.md

수치와 조건(Google Cloud `europe-west4`, `c4-standard-16` 16 vCPU / 60 GB, NixOS 24.05,
Linux 6.6.41, Rust 1.77.2, Criterion 워밍업 + 50 샘플):

- `rayon::join` 1회 호출 오버헤드 **약 15 ns**(본문 서술 15–20 ns). 오버헤드가 1 % 미만이 되려면
  최소 작업 단위가 **약 1 µs**여야 한다.
- 1 → 16 스레드에서 **약 14 배** 선형 확장(전체 작업 시간이 초 단위일 때).
- 총 시간이 **µs 단위**면 16 스레드가 1 스레드보다 **느리다**.
- 16 코어에 32 스레드를 쓰면 **약 60 배 저하**(락프리 큐 재시도 경쟁으로 판단).
- Rayon 라이선스: **확인하지 못함**(spice README 에 표기 없음).
- **수치의 대상 작업은 "완전 균형 이진 트리 합산"**이며 마인크래프트 틱 워크로드가 아니다.

판정: **보류.** 우리 fork-join 스코프의 배관은 스코프당 30 µs, 틱당 8.5–9 스코프로 총 0.25 ms 다
(`worklog/27`). Rayon 의 15 ns `join` 은 훨씬 싸지만, **병목은 스케줄러가 아니라 파트 안의 중복
작업**이다(`worklog/27` §4.1). 스케줄러를 바꿔도 그 중복은 그대로 남는다.

### 3.2 Taskflow / oneTBB

| 기술 | 1차 출처 | 수치 | 라이선스 | 판정 |
|---|---|---|---|---|
| **Taskflow** | https://raw.githubusercontent.com/taskflow/taskflow/master/README.md | 측정 없음(TPDS 2022 논문 인용만 확인) | MIT | **원리만** — C++20 헤더 전용이라 Rust 의존 추가 불가. "틱 단계 의존 그래프"는 우리 `spawn_urgent`/`help` 모델에 대응한다 |
| **oneTBB** | https://raw.githubusercontent.com/oneapi-src/oneTBB/master/README.md | 측정 없음 | Apache-2.0 | **원리만** — "스레드가 아닌 논리적 병렬성"을 명시하는 API 설계 |

### 3.3 OCC / MVCC / RCU / 세대 기반 자원 관리

**Silo** — https://raw.githubusercontent.com/stephentu/silo/master/README.md
원리: "Speedy Transactions in Multicore In-Memory Databases"(SOSP 2013)의 프로토타입,
**에픽 기반 커밋 프로토콜 + 낙관적 동시성 제어(OCC)**, 기본 인덱스 트리로 **Masstree**,
`CHECK_INVARIANTS=1` 로 불변식 검증. 수치: **측정 없음**(TPC-C 실행 방법만 확인).
라이선스: **확인하지 못함**(저장소 README 에 없음, dbdb.io 는 MIT 로 기록).

판정: **원리만.** 우리 엔진은 단일 틱 스레드가 상태를 직렬 커밋하는 구조라 MVCC 가 요구하는
"버전 체인 + 읽기 스냅샷"이 없다.

### 3.4 락프리·대기프리 자료구조

1차 출처: https://docs.kernel.org/networking/af_xdp.html
커널 AF_XDP 의 링은 **SPSC(single-producer/single-consumer)** head/tail 링이며, 여러 프로세스가
동시 접근하면 안 된다고 명시한다. **커널 차원의 락프리는 "링별 단일 소비자"라는 강한 가정 위에
있다.** 우리처럼 여러 헬퍼 스레드가 큐를 공유하는 구조에 그대로 가져올 수 없다.
대기프리 자료구조의 공개 수치 비교는 **확인하지 못함**.

### 3.5 PDES / 인과관계 보존 병렬 실행

1차 출처 **확인하지 못함**. `worklog/16` §6 에 Sloot 2015 Local Causality Constraint 논문 URL 이
기록되어 있으나 이번 세션에서 재열람하지 않았다.

---

## 4. 네트워크 및 I/O

### 4.1 Tokio — 유지

https://raw.githubusercontent.com/tokio-rs/tokio/master/README.md
멀티스레드 작업 훔치기 스케줄러 + OS 이벤트 큐 기반 리액터(epoll, kqueue, IOCP) + 비동기 TCP/UDP.
라이선스 MIT, MSRV 1.85.

**우리 엔진은 이미 tokio 위에 있다.** 즉 **Windows = IOCP(사용 중), Linux = epoll(사용 중),
io_uring = 미사용**. 판정: **유지.**

### 4.2 Monoio — 불채택

https://raw.githubusercontent.com/bytedance/monoio/master/README.md ·
https://raw.githubusercontent.com/bytedance/monoio/master/docs/en/benchmark.md

원리: **thread-per-core** 모델의 순수 Rust 비동기 런타임, io_uring/epoll/kqueue 지원.
**Windows 지원은 "Experimental … on the way"이며 아직 없다.** 라이선스 MIT 또는 Apache-2.0.

수치와 조건(ByteDance 프로덕션 네트워크, 서버 **Intel Xeon Gold 5118 @2.30 GHz, Intel X710
10GbE**, Linux 5.15.4, rust nightly-2021-11-26):

- **단일 코어 + 소수 연결에서는 Monoio 의 지연이 Tokio 보다 높아 처리량이 더 낮았고, 그 차이는
  io_uring 과 epoll 의 차이 때문**이라고 문서에 명시.
- 단일 코어에서는 Monoio 가 Tokio 보다 약간 우세, **4 코어에서 Tokio 의 약 2 배**,
  **16 코어에서 거의 3 배**의 피크.
- Glommio 는 Monoio 와 같은 모델이라 수평 확장성은 좋지만 피크는 Monoio 에 밀린다.
- 연결 수가 늘면 Monoio 가 최저 지연·최저 CPU.

판정: **불채택.** ①**Windows 주 대상에 적용 불가**, ②위 수치는 **HTTP/에코 계열 워크로드**라 우리
TCP 패킷 경로에 그대로 옮길 수 없다, ③우리 프로토콜은 이미 틱당 write 1 회로 **배치된 뒤에
소켓으로 나가므로**(`soulshale-net/src/outbound.rs`) 수신 배치 이득이 없다.

### 4.3 Glommio / Seastar / DPDK / AF_XDP

| 기술 | 1차 출처 | 판정 |
|---|---|---|
| Glommio | Monoio 벤치 문서에서 비교 대상으로만 확인. **자체 출처·수치·라이선스 미확인** | **판정 보류** |
| Seastar | 확인하지 못함 | **판정 불가** |
| DPDK | 확인하지 못함. `worklog/16` §2.3 은 "NIC 언바인딩·hugepage·IOMMU 요구, 마인크래프트 패킷률은 일반 소켓 능력의 두 자릿수 아래"로 이미 기각했다. **이번 조사에서 그 근거 수치를 새로 확인하지 못했으므로 기존 기록의 범위에서만 유효** | **불채택** |
| AF_XDP | https://docs.kernel.org/networking/af_xdp.html — XSK 소켓 + UMEM + RX/TX/FILL/COMPLETION 링(모두 SPSC), XDP_SKB/XDP_DRV 모드, zero-copy 바인드와 copy 폴백, 멀티버퍼. **선행 조건**: XDP 프로그램 로드와 XSKMAP 등록이 반드시 필요하고, NIC 큐 ID 에 바인딩해야 그 큐로 향하는 트래픽만 받는다. UMEM 청크 크기는 **2K 또는 4K** 로 제한 | **불채용** — Windows 에 AF_XDP 가 없고, Linux 에서도 패킷률이 XDP 를 정당화할 수준인지 확인하지 못했다 |

### 4.4 버퍼 재사용 / 복사 최소화 / 브로드캐스트

외부 1차 출처로 확인 가능한 수치는 없다. **우리 엔진 측 실측만 있다**: `worklog/24` §6.1 은
트래킹이 틱당 1 568.7 KiB 를 할당하지만 실제 전송 바이트는 282 KB 라고 기록했다(보정 전 값).
`encode_update` 가 메시지마다 `Vec` 1 개 + 패킷마다 `Arc<SharedPacket>` 1 개(그 안에 본문
`Vec<u8>`)를 새로 만들고, `FanOut` 이 이를 **아레나에 다시 프레임으로 써서 본문이 두 번
만들어진다**(`soulshale-game/src/player/encode.rs:895`, `crates/soulshale-server/src/players.rs:99-208`).

---

## 5. 데이터베이스 및 저장

| 기술 | 1차 출처 | 수치 | 라이선스 | 판정 |
|---|---|---|---|---|
| **RocksDB** | https://raw.githubusercontent.com/facebook/rocksdb/main/README.md | **측정 없음**(README 에 수치 없음) | **GPLv2 또는 Apache-2.0** 듀얼 | **원리만** — LSM 설계, 쓰기·읽기·공간 증폭 트레이드오프, 다중 스레드 컴팩션. 바닐라 region 포맷 호환이 전제라면 포맷 자체를 바꿔야 하므로 단독 도입은 부적합 |
| **SQLite WAL** | https://sqlite.org/wal.html | 문서 서술만 | 퍼블릭 도메인 | **원리만** — 아래 §5.1 |
| **LMDB** | 확인하지 못함 | — | — | **판정 불가** |
| **Silo** | §3.3 | 측정 없음 | 확인하지 못함 | **원리만** |

**Minecraft 청크 저장에서 LSM 대 region 파일의 처리량·지연 비교 수치는 공개 1차 출처에서 확인하지
못했다.** 따라서 "LSM 이 더 빠르다/느리다"는 주장을 이 문서에서 하지 않는다.

### 5.1 SQLite WAL 에서 가져올 원리 — group commit

https://sqlite.org/wal.html 에서 확인한 사실:

- WAL 은 원본 DB 를 보존하고 변경을 별도 WAL 파일에 append 한다. 커밋 레코드가 append 되면
  COMMIT 이 성립한다.
- `wal-index`(공유 메모리 mmap 파일)로 리더가 페이지를 빠르게 찾는다. 리더는 writer 를 막지 않고
  writer 는 reader 를 막지 않는다.
- 체크포인트는 기본 WAL 1000 페이지(≈4 MB) 초과 시 자동 실행되고, 페이지를 오름차순으로 순차
  write 한다.
- `PRAGMA synchronous=NORMAL` 이면 커밋 시 sync 를 생략하고 **체크포인트가 유일한 sync 지점**이
  된다. 그 결과 체크포인트는 쓰기 트랜잭션보다 느리다.
- 체크포인트는 동일 호스트의 공유 메모리를 요구하므로 **네트워크 파일시스템에서 불가**하다.
- 읽기 성능이 WAL 크기에 반비례해 저하되므로 주기적 체크포인트가 중요하다.
- 2026-03-13 자 3.51.3 에서 WAL-Reset 버그(동시 커밋·체크포인트 경쟁으로 DB 손상 가능)가
  수정되었다.

우리 엔진 적용: 우리 `RegionFile::sync()` 은 헤더가 dirty 일 때만 **2 회** `sync_data()` 를
호출하고, `writer.rs` 는 백그라운드 스레드 1 개가 순서대로 처리한다. SQLite WAL 의 "커밋은 sync
하지 않고 체크포인트만 sync 한다"는 **group commit** 형태를 region 저장에 적용하면 sync 횟수를 줄일
여지가 있다. **원리만 가져와 독자 구현.**

우리 엔진은 `region.rs:141` 의 "crash the next write_record stops at" 시험으로 장애 복구 경계를
이미 검증하고 있다.

---

## 6. 메모리 및 CPU

### 6.1 mimalloc

https://microsoft.github.io/mimalloc/index.html ·
https://raw.githubusercontent.com/microsoft/mimalloc/dev3/readme.md

원리: **free list sharding**(페이지 단위 작은 리스트로 단편화·지역성 향상) +
**free list multi-sharding**(페이지마다 스레드 로컬 free 리스트와 concurrent free 리스트를 분리해
원격 해제가 **단일 CAS** 로 가능, 경합이 힙 전체에 분산) + eager page purging + 1 순위 힙 +
**메타데이터 오버헤드 약 0.2 %**. 보안 모드 페널티는 벤치마크 평균 **약 10 %**.

수치와 조건 — **README 의 성능 절은 마지막 갱신 2021-01-30** 이며 문서 스스로 "한참 지났고 …
YMMV"라고 경고한다. 16 코어 AMD 5950x @3.4 GHz, 32 GiB DDR4-3600, Ubuntu 20.04, glibc 2.31,
GCC 9.3.0, mimalloc v1.7.0 vs tcmalloc 2.8.1 / jemalloc 5.2.1 / tbb 2020.3 / rpmalloc / Hoard /
Mesh / glibc:

- `leanN` 에서 **tcmalloc 대비 13 % 속도 향상**("할당자가 20 % 를 쓴다고 보면 1.6 배")
- `sh6bench` 에서 **jemalloc 보다 2.5 배 이상 빠름**
- `sh8bench`(스레드 간 객체 이동 추가)에서 tcmalloc 이 직전 대비 **10 배 느려짐**
- `xmalloc-testN`(일부 스레드는 할당만, 다른 스레드는 해제만)에서 비경합 스레드 로컬 free list 가
  크게 우세
- `cache-scratch`(false sharing)에서 tbb/rpmalloc/mesh 만 완전히 회피

2 차 환경: AWS `c5.18xlarge`(2×18 코어 Cascade Lake, 144 GiB), Ubuntu 20.04, Clang 10.0.0.
라이선스 MIT.

판정: **유지.** 우리는 이미 x86-64 Linux 에서 jemalloc, 그 외 mimalloc 을 쓰고, mimalloc 경로는
128 KiB 이상 블록에 전용 페이지를 따로 부여하는 자체 래퍼를 갖는다
(`crates/soulshale/src/alloc.rs:42-113`). **스레드별 아레나는 두 할당기 모두 이미 제공한다**
(jemalloc tcache, mimalloc theap). `CHANGELOG.md:216-217` 의 A/B 가 이미 있듯 **할당기 선택 자체는
끝났고, 남은 여지는 할당률 자체를 줄이는 것**이다.

### 6.2 jemalloc / TLSF

- jemalloc: https://jemalloc.net/ — "단편화 회피와 확장 가능한 동시성 지원". **수치 확인하지
  못함**(미러 벤치마크 페이지 404). **라이선스 본문을 열람하지 못했다.**
- TLSF: **확인하지 못함.**

### 6.3 캐시 지역성 / 프리페치 / 아레나 / SIMD / NUMA / 분기 예측

1차 출처: https://nnethercote.github.io/perf-book/print.html

확인된 내용: LTO 가 **10–20 % 이상** 런타임 속도 개선 가능, `codegen-units = 1` 이 속도와 바이너리
크기 개선, **`-C target-cpu=native` 가 SIMD 자동화 발견 시 속도 개선**, **대체 할당기가 실무에서
큰 속도·메모리 개선을 보였음**, `parking_lot` 은 "표준 라이브러리가 상당히 개선되어 측정 후
전환하라"고 명시, `panic="abort"` 가 크기·속도 소폭 개선, `core::arch` SIMD 인트린식,
캐시 미스·분기 예측 최소화 원칙. Rust 컴파일러 자체가 PGO 를 써서 **10 % 이상** 얻었다는 링크.
"Benchmarks" 장의 원칙: **"코드는 크기 감소보다 알고리즘·자료구조 변경의 이득이 크다."**

우리 엔진 적용: `Cargo.toml` 에 이미 `bumpalo`(아레나)와 `arc-swap` 이 있다. SIMD 는 우리
`entity/sections.rs` 의 `Boxes` 가 좌표별 컬럼이므로 벡터 폭 정렬 조건만 추가하면 되지만,
`worklog/15` §15 와 `worklog/16` §2.2 가 이미 SIMD 후보를 **미검증**으로 분류했다.
**NUMA 는 수치 확인하지 못함.**

---

## 7. 컴파일러 및 압축

### 7.1 BOLT / PGO

**BOLT** — https://arxiv.org/abs/1807.06735
원리: LLVM 기반 **링크 이후(post-link)** 최적화 도구, 샘플 기반 프로파일링, 함수 재배치로 코드
레이아웃 최적화.
수치와 조건(Facebook 데이터센터 워크로드와 오픈소스 컴파일러 GCC/Clang):

- 데이터센터 애플리케이션에서 **프로파일 기반 함수 재배치 + LTO 위에 최대 8.0 %** 속도 향상
- GCC/Clang 컴파일러 바이너리에서 **FDO + LTO 위에 최대 20.4 %**
- **FDO 와 LTO 없이 빌드하면 최대 52.1 %**
- 저장소 라이선스 파일은 **확인하지 못함**(코드는 LLVM 프로젝트).

**PGO** — perf-book: "프로파일 데이터를 수집해 두 번째 컴파일에 guiding 하면 **런타임 속도를 10 %
이상** 개선할 수 있다", `cargo-pgo` 가 PGO 와 BOLT 를 함께 지원.

판정: **후보, 단 인프라 0건.** 우리 `release` 프로파일은 이미 fat LTO + CGU 1 이라 BOLT 의
"LTO 위" 이득 구간(≤8 %)에 해당하고, LTO 없이 빌드하면 되돌리는 52 % 구간은 우리 배포 빌드에는
해당하지 않는다. 도입 비용은 CI 파이프라인 신설 + **부트스트랩이 아닌 실제 플레이 부하 프로파일
수집** + 배포 파이프라인 변경이다. **문헌 수치만으로 효과를 판단할 수 없고 우리 부하에서 측정해야
한다.**

**LTO / CGU=1**: perf-book 10–20 % 이상. **이미 `release` 에 적용**(`release-fast` 만 미적용).
판정: **완료.**

**`target-cpu=native`**: perf-book 이 SIMD 자동화 발견 시 개선이라고 서술. 판정: **보류** — 배포
바이너리 호환성 검토 필요.

**Cranelift**: perf-book — 컴파일 시간을 줄이지만 생성 코드 품질이 낮아 **dev 빌드용**, release
비권장. 수치 없음. 라이선스 확인하지 못함. 판정: **불채택.**

**DynASM / AOT / JIT / 코드 특수화**: **확인하지 못함.**

### 7.2 압축 — 동일 조건 실측 비교

1차 출처: https://raw.githubusercontent.com/inikep/lzbench/master/README.md
조건: **lzbench 2.4**(`lzbench24_x86_64-linux-gnu-gcc15`, gcc 15.2.0), `-eALL -t8,8 -o1c4`,
**AMD EPYC 9555P @3.20 GHz**(governor=performance, 터보 비활성), **Ubuntu 26.04**, **Silesia
코퍼스**. 단일 스레드(압축/해제 MB/s, 비율):

| 코덱 | 압축 | 해제 | 비율 |
|---|---:|---:|---:|
| libdeflate 1.26 -1 | 202 | 783 | 34.68 |
| libdeflate 1.26 -6 | 82.1 | 820 | 31.85 |
| libdeflate 1.26 -12 | 4.73 | 832 | 30.52 |
| zlib 1.3.2 -1 | 89.0 | 297 | 36.45 |
| zlib 1.3.2 -6 | 26.8 | 314 | 32.19 |
| zlib-ng 2.3.3 -1 | 196 | 466 | 44.41 |
| zlib-ng 2.3.3 -6 | 62.1 | 498 | 32.51 |
| zstd 1.5.7 -1 | 411 | 1351 | 34.53 |
| zstd 1.5.7 --fast=--5 | 563 | 1949 | 48.61 |

멀티스레드(4 MB 블록, 코어 고정): zlib -6 은 T1 26.4 → T8 197 → T32 613 MB/s, zstd -1 은
400 → 3039 → 8672 MB/s.

각 코덱의 원리(각 README 확인): libdeflate 는 전체 버퍼 DEFLATE + **런타임 CPU 기능 감지**로
AVX2/AVX-512 코드 선택 + **레벨 12 까지** + 스트리밍 미지원(1 MB 미만 청크 최적). zlib-ng 은
zlib 호환 API + SIMD 인트린식 + "x86-64 에서 스톡 zlib 보다 약 4 배 빠를 수 있다"는 주장(자체 조건
미공개). Zstandard 는 빠른 엔트로피 단계(Huff0/FSE) + RFC 8878 형식 안정 + 음수 레벨 + **사전
학습 모드**.

판정:

- **libdeflate 유지** — 동일 레벨에서 zlib 보다 압축 2.3 배(zlib-ng 와는 거의 동등) 빠르고 해제는
  1.6 배 빠르다. 네트워크 청크 패킷은 **DEFLATE 포맷 고정**(바닐라 클라이언트 호환)이라 zstd 는
  포맷 제약으로 배제된다.
- **zlib-ng 보류** — 저장 deflate 는 `flate2` 의 `zlib-rs` 기능을 쓰는데, **lzbench 에 zlib-rs
  수치가 없어서 교체 이득을 판단할 근거가 없다.** libdeflate 대비 압축 202 vs 196 MB/s 로 동급이고
  해제는 libdeflate 가 1.7 배 빠르다.
- **Zstandard 불채택** — 네트워크 포맷 제약, 저장 포맷은 바닐라 호환 우선.

**libdeflate 공식 벤치 위키는 존재하지 않는다**(https://github.com/ebiggers/libdeflate/wiki 는 Home
페이지만 있다). 따라서 libdeflate 수치는 전부 lzbench 의 동등 조건 비교에서 나왔다.

---

## 8. 분산 게임 서버

동적 공간 분할, 상태 소유권 이전, 지역 간 통신, 부하 분산, 단일 서버 효율을 훼손하지 않는 수평
확장 — **이번 조사에서 1차 출처를 직접 열람하지 못했다.**

따라서 `worklog/28` 의 Folia 리전 스레딩, tuff 소유권 토큰, Pumpkin Entity Islands 같은 항목은
**그 문서의 조사 범위**에서만 유효하며, 여기서 새로 확인한 것으로 적을 수 없다. Folia 계열은 바닐라
정확성 포기를 전제하므로 우리 엔진의 기본 프로필 채택 근거가 되지 않는다.

---

## 9. 적용 후보 요약

| 후보 | 대상 | 근거 수치(조건) | 비용 | 라이선스 | 판정 |
|---|---|---|---|---|---|
| libdeflate 유지 | 네트워크 청크 패킷 | lzbench 2.4, EPYC 9555P, Silesia: zlib 89.0 / zlib-ng 196 / libdeflate 202 MB/s 압축, 해제 297/466/783 | 없음 | MIT | **유지** |
| zlib-ng | 저장 deflate(zlib-rs 대체) | lzbench: zlib-ng -6 62.1 MB/s / 32.51 vs libdeflate -6 82.1 / 31.85 | 소 | zlib | **보류** — zlib-rs 수치 없음 |
| Zstandard | 저장 계층 | lzbench: zstd -1 411 MB/s / 34.53 | 중(포맷 분기) | BSD/GPLv2 | **불채용** |
| mimalloc / jemalloc | 전역 할당기 | CHANGELOG #591: jemalloc 전환 시 메모리 15–35 MiB 감소 | 이미 적용 | MIT / 확인하지 못함 | **유지** |
| 스레드별 아레나 추가 | — | mimalloc theap / jemalloc tcache 이미 제공 | 없음 | — | **불채용**(이미 구현) |
| **할당률 감소(트래킹)** | entity tracking | 보정된 틱 값 3 067 allocs / 1 138.3 KiB, 트래킹이 **64.9 % / 40.1 %** | 중(코어 수정) | 자체 | **최우선** |
| Rayon 도입 | 틱 병렬화 | spice(c4-standard-16): join ~15 ns, 1→16 스레드 ~14 배, µs 작업은 16 스레드가 오히려 느림, 32 스레드 ~60 배 저하 | 중(의존 + 재작성) | 확인하지 못함 | **보류** — 병목은 스케줄러가 아니라 `deliver.rs` 중복 질의 |
| Taskflow 원리 | 틱 단계 의존 그래프 | 수치 없음(C++ 전용) | 중(독자 구현) | MIT | **원리만** |
| oneTBB | 스케줄러 | 수치 없음(C++ 전용) | 중 | Apache-2.0 | **원리만** |
| Silo OCC/에픽 커밋 | 동시성 제어 | 수치 없음 | 중(독자 구현) | 확인하지 못함 | **원리만** |
| Tokio 유지 | 네트워크 I/O | Windows = IOCP, Linux = epoll 사용 중 | 없음 | MIT | **유지** |
| Monoio | Linux 네트워크 런타임 | ByteDance(Xeon Gold 5118, X710 10GbE): 4 코어 Tokio 의 ~2 배, 16 코어 ~3 배. **Windows 미지원** | 대(재작성) | MIT/Apache-2.0 | **불채용** |
| Glommio / Seastar | — | 자체 출처 미확인 | — | 확인하지 못함 | **판정 보류** |
| DPDK / AF_XDP | NIC 레벨 수신 | AF_XDP: XDP 프로그램·NIC 큐 바인딩 필수, UMEM 청크 2K/4K | 대(선행조건) | BSD 계열 | **불채용** |
| RocksDB (LSM) | 청크 저장 | README 수치 없음. **Minecraft 에서 LSM vs region 비교 수치 확인하지 못함** | 대(포맷 호환 파괴) | GPLv2/Apache-2.0 | **원리만** |
| **SQLite WAL group commit** | region sync | wal.html: `synchronous=NORMAL` 이면 체크포인트가 유일한 sync 지점 | 중(독자 구현) | 퍼블릭 도메인 | **원리만 — 적용 후보** |
| BOLT | 배포 바이너리 | arXiv 1807.06735: 데이터센터 앱에서 PGO 함수 재배치 + LTO 위 최대 8.0 %, FDO·LTO 없으면 52.1 % | 중(CI 신설 + 부하 프로파일 수집) | 확인하지 못함 | **후보** — 인프라 0건, 우리 부하 실측 필수 |
| PGO | 배포 바이너리 | perf-book: 10 % 이상(Rust 컴파일러 사례) | 중(CI 신설) | 문서 | **후보** — 인프라 0건 |
| LTO / CGU=1 | 빌드 | perf-book: 10–20 % 이상. **이미 `release` 에 적용** | 없음 | — | **완료** |
| target-cpu=native | 빌드 | perf-book: SIMD 자동화 발견 시 개선 | 소(배포 호환성) | 문서 | **보류** |
| Cranelift | dev 빌드 | perf-book: 컴파일 시간↓, 코드 품질↓, release 비권장 | 소 | 확인하지 못함 | **불채용** |
| Box2D / Rapier | 물리·공간 검색 | Box2D: MIT, 2D 전용. Rapier: 수치 없음 | 대(바닐라 물리 파괴) | MIT / 확인하지 못함 | **불채용** — 원리만 |
| Bevy / EnTT / flecs / MassEntity | ECS | Bevy·EnTT 수치 없음 | 중(중복) | MIT 등 | **불채용** — 이미 SoA·섹션 인덱스 보유 |

---

## 10. 확인하지 못한 것

1. **1차 출처를 열람하지 못한 기술** — flecs, hecs, Unity DOTS, Bullet, LMDB, Glommio(자체),
   Seastar, DPDK, DynASM, TLSF, PDES(Sloot 2015).
2. **라이선스를 확인하지 못한 것** — jemalloc 본문, Rapier, Silo, Rayon, Unreal MassEntity,
   Cranelift, BOLT 저장소.
3. **libdeflate 공식 벤치 위키는 존재하지 않는다.** libdeflate 수치는 전부 lzbench 2.4 의 동등 조건
   비교에서 나왔고, **zlib-rs 수치는 미측정**이다.
4. **Minecraft 청크 저장에서 LSM vs region 파일의 지연·처리량 비교 수치는 공개 1차 출처에서 확인하지
   못했다.**
5. **mimalloc 성능 절은 2021-01-30 갱신본**이며 문서 자체가 "오래됐고 다른 할당기도 개선되었다"고
   경고한다. 상대적 우위 확정에 쓰지 않는다.
6. **BOLT/PGO 의 우리 부하에서의 효과는 측정하지 않았다.** 문헌 수치(8.0 %, 10 % 이상)만 존재하고
   우리 엔진에는 PGO/BOLT 인프라가 0건이다.
7. **Rayon 수치의 대상 작업은 "완전 균형 이진 트리 합산"**이며 마인크래프트 틱 워크로드가 아니다.
8. **분산 게임 서버 축(§8)**은 1차 출처를 직접 열람하지 못했다.

---

## 11. 다음 단계

1. **`deliver.rs` 의 파트별 중복 `near_rows` 질의 제거** — Rayon 도입보다 우선이다. 그 전후로
   helpers 0 → 7 의 스레드 시간 배율을 다시 재면 "병렬화 대상 목록이 비어 있는지"를 판정할 수 있다.
2. **트래킹 할당 감소** — 보정된 기준에서 트래킹이 할당 횟수의 64.9 %, 바이트의 40.1 % 다.
   `encode_update` 의 스크래치 버퍼화와 `FanOut` 의 이중 인코딩 제거가 후보(`worklog/24` §6.1).
3. **`RegionFile::sync()` 의 group commit** — SQLite WAL 의 "체크포인트만 sync" 원리. sync 횟수
   감소 여부는 저장 지연 측정 경로를 확보한 뒤에 판단한다(그 경로가 아직 없다).
4. **PGO/BOLT 는 인프라 0건**이므로, `release-fast` → `release` 기준선 정리(`worklog/16` §1) 후
   부트스트랩이 아닌 실제 플레이 부하로 프로파일을 수집하는 CI 경로를 먼저 설계한다.

---

## 12. 재현

이 문서의 모든 URL 과 수치는 조사 시점(2026-12-07)에 확인한 1차 출처에서 가져왔다. **우리 엔진에서
다시 측정한 것은 §0.1·§0.2 의 로컬 값뿐이며, §1–§8 의 어느 수치도 우리 엔진의 측정 결과가 아니다.**
