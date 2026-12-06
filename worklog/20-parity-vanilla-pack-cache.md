# 20. parity 스위트가 느린 진짜 이유 — 시나리오마다 바닐라 팩을 다시 받는다

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.11`, Minecraft 26.3, HEAD `7601fd01 Land release/beta.11`
목표 연결: §3(참조 서버 차등 시험), §13(검증 없이 완료 보고 금지), §10(측정 편향·작업량 불일치 방지)

`worklog/18` 은 `xtask` 를, `worklog/19` 는 검증 모드와 JaCoCo 를 고쳤다. 그런데 정작
**parity 스위트 자체가 1시간 안에 끝나지 않는다.** 671개 시나리오 전체 실행은 두 번 모두
1시간 제한에 걸려 결과가 유실됐다. 이 문서는 그 원인을 규명하고 고친 기록이다.

---

## 1. 증상 — 8워커인데 CPU 를 1.5코어만 쓴다

`crates/soulshale-test/src/runner.rs` 의 `check_where` 는 시나리오를 `available_parallelism()`
(8)개 워커로 돌린다. 그런데 측정된 CPU 는 8코어 중 1.2~1.5코어였다.

| 측정 | 값 |
|---|---|
| 프로세스 CPU / 벽시계 (53분 실행) | 2 274 s / 3 180 s = 0.72 코어 |
| 20초 구간 프로세스 CPU | 28.25 s / 20 s = 1.41 코어 |
| 그 구간에서 CPU 를 쓴 스레드 | 6개 (상위 2개가 2.5 s, 2.2 s = 각 12 %) |
| 샘플링한 스레드 상태 | 대부분 `Wait`(`UserRequest` = 사용자 모드 락/조건변수) |

워커가 8개인데 6개만 깨어 있고, 깨어 있는 워커도 12 %만 일한다. **대부분의 시간을 락이나
I/O 대기로 보내고 있다**는 뜻이다. 처음에는 프로세스 전역 락을 의심했다.

---

## 2. 계측 — `SOULSHALE_PROGRESS`

`check_tier` 는 실패 목록을 **모두 모은 뒤 마지막에 한 번** 출력한다. 그래서 실행이
중간에 끊기면 무엇이 돌았는지 하나도 알 수 없다. `runner.rs` 에 환경변수로 켜지는 진행
로그를 추가했다.

- `check_where`: 시나리오마다 `scenario <이름> ok|FAILED in <초>` 한 줄.
- `stream`: 기록마다 `<이름> [serial|parallel] build <초>, ticks <초>` 한 줄.

`build` 는 `factory()` + setup + `settle_light()` + `add_entities()`, `ticks` 는 그 뒤
틱 루프 전체다. 기본 동작은 바뀌지 않는다(환경변수가 없으면 아무것도 찍지 않는다).

### 2.1 결과 — 40개 중 9개가 전체 시간의 95 %를 쓴다

샤드 1/16(비데이터팩 40개) 실행, **총 280.71 s, 40/40 통과**:

| 시나리오 | build | ticks | 합계 |
|---|---:|---:|---:|
| `block_anvil_enchant_player_random` | 83.334 + 50.993 | 0.539 + 0.084 | **247.707** |
| `dimension_end_dragon_portal` | 115.814 + 48.888 | 18.987 + 1.675 | **277.238** |
| `command_feedback_errors` | 110.894 + 64.651 | 0.029 + 0.038 | **271.089** |
| `block_use_swing_fence` | 111.777 + 64.567 | 0.053 + 0.085 | **271.581** |
| `dimension_teleport` | 87.398 + 73.045 | 0.763 + 3.070 | **264.918** |
| `fluid_nether` | 61.867 + 24.413 | 3.100 + 2.086 | **165.139** |
| `block_creaking_heart_protector` | 0.563 | 112.736 | **113.358** |
| `block_piston_item_in_base` | 0.555 | 112.704 | **113.272** |
| `command_villager_type_name` | 0.027 | 112.620 | **112.664** |
| 나머지 31개 | 0.05~4.3 | 0.003~6.7 | 0.08~10.96 |

`build` 가 83~116초인 시나리오는 **전부 `dimensions: true`** 다. `dimensions` 시나리오는
`worklog/19` 의 수정으로 serial/parallel 두 번 기록하므로 `build` 가 두 번 찍힌다.

`command_villager_type_name` 은 **6틱**짜리 시나리오인데 112초가 걸린다. 시나리오 작업량이
원인이 아니라는 뜻이다.

---

## 3. 원인 — 캐시 심링크가 Unix 전용이다

`crates/soulshale-test/src/server_world.rs`:

```rust
let cache = std::fs::canonicalize(&cache).unwrap_or(cache);
#[cfg(unix)]
std::os::unix::fs::symlink(&cache, dir.join("cache")).map_err(io)?;
```

`ServerBuilder` 는 바닐라 팩을 `<서버 dir>/cache` 에서 찾는다
(`net.rs::prepare` → `soulshale_datapack::vanilla::ensure_vanilla_pack(cache, None)`).
`ensure_vanilla_pack` 은 `cache/vanilla/<SERVER_JAR_SHA1>/.complete` 가 있으면 즉시
돌아가고, 없으면 **Mojang 에서 서버 jar 를 받아 9 886개 파일을 풀어낸다.**

Unix 에서는 `dir/cache` 가 공유 캐시로 심링크되어 이 검사가 항상 통과한다.
**Windows 에서는 심링크 줄 자체가 컴파일되지 않는다.** 그래서 `dimensions` 시나리오마다
새 임시 디렉터리를 만들고 그 안에서 바닐라 팩을 다시 받고 다시 풀었다.

### 3.1 증거

실행 중이던 프로세스가 남긴 임시 디렉터리 85개:

```
soulshale-dimensions-10212-160\cache   4 852 파일 / 3.3 MB   (LinkType 없음 = 실제 디렉터리)
soulshale-dimensions-10212-161\cache   4 853 파일 / 3.3 MB
soulshale-dimensions-10212-162\cache   5 108 파일 / 3.4 MB
```

- `LinkType` 이 비어 있다. 심링크가 아니라 실제 디렉터리다.
- 파일 수가 4 852~5 108로 들쭉날쭉하다. 추출이 도중에 끊긴 것이다.
- 20초 구간의 프로세스 I/O: `read 27.59 MB / 79 627 ops`, `other 104.21 MB`(네트워크),
  `write 15.34 MB / 12 663 ops`.

**네트워크로 나가는 트래픽이 있었다.** 바닐라 팩을 받고 있었다는 직접 증거다.
119개 `dimensions` 시나리오 × 2회 기록 = 238회 다운로드·추출이다.

### 3.2 왜 헤드리스 시나리오까지 느려졌나

`build` 가 0.5초인데 `ticks` 가 112초인 세 시나리오는 스스로 느린 게 아니라 **디스크가
포화되어 같이 막힌 것**이다. 세 시나리오는 거의 같은 시각(112.6~112.7초)에 끝났고,
그때까지 6~7개의 서버가 각자 9 886개 파일을 쓰고 있었다.

---

## 4. 수정

### 4.1 `ServerBuilder::cache_dir()`

심링크·정션·권한에 의존하지 않도록, 캐시 디렉터리를 빌더가 직접 받게 했다.

```rust
/// Where the Vanilla data pack and the hardware score are cached, instead of `<dir>/cache`.
/// The cache holds nothing of a world: several servers may share one, and the first to
/// extract the pack wins (the parity harness runs a server per scenario).
pub fn cache_dir(&mut self, cache: impl Into<PathBuf>) -> &mut Self
```

`start()` 에서 `let cache = self.cache.unwrap_or_else(|| dir.join("cache"));` 로 확정하고
다음 세 곳이 `dir` 대신 `cache` 를 받는다.

| 함수 | 변경 전 | 변경 후 |
|---|---|---|
| `hardware::Hardware::setup` | `dir` → `dir.join("cache").join("hardware.toml")` | `cache` → `cache.join("hardware.toml")` |
| `plugins::load` → `hosting::server_jar` | `dir.join("cache")` | `cache` |
| `net::prepare` | `let cache = dir.join("cache");` | `cache` 인자 |

`net::prepare` 는 세션 녹화 경로에 `dir` 을 계속 쓰므로 `dir` 과 `cache` 를 둘 다 받는다.
`world_format::open_offline` 의 `load_world_packs` 는 오프라인 경로라 그대로 둔다.

### 4.2 `server_world.rs`

Unix 전용 심링크를 지우고 공유 캐시를 넘긴다.

```rust
let mut builder = ServerBuilder::new(&dir);
builder
    .vanilla_pack(soulshale_server::VanillaPack::Download)
    .network(false)
    .harness()
    .cache_dir(&cache);
```

---

## 5. 검증

### 5.1 회귀 시험

`server_world::tests::the_scenario_server_shares_the_vanilla_pack_cache`:
`command_snbt_errors`(`dimensions`, 2틱)로 서버를 하나 띄우고

1. 공유 캐시 `vanilla/<sha1>/.complete` 가 존재하고,
2. 시나리오 디렉터리에 `cache` 가 **없는지**를 확인한다.

### 5.2 변이 시험

| 상태 | 결과 |
|---|---|
| 수정 적용 | **통과**, 2.33 s |
| 변이: `.cache_dir(&cache)` 제거 | **FAILED**, 33.53 s — `the scenario directory has no cache of its own: ...\soulshale-dimensions-31856-0` |
| 복원 후 `cargo test -p soulshale-test --lib` | **5 passed / 0 failed**, 1.61 s |

변이 상태에서 33.53초가 걸린 것 자체가 결함의 크기를 보여준다. 수정 후에는 2.33초다.

### 5.3 parity 재측정 — 샤드 1/16

| 항목 | 수정 전 | 수정 후 |
|---|---:|---:|
| 샤드 1/16 합계 | 280.71 s | **60.62 s** |
| 배율 | — | **4.63×** |
| 통과 | 40/40 | 40/40 |

`dimensions` 시나리오 6개의 `build`:

| 시나리오 | 수정 전 serial | 수정 후 serial | 수정 후 parallel |
|---|---:|---:|---:|
| `block_anvil_enchant_player_random` | 83.334 | 46.481 | 6.439 |
| `dimension_end_dragon_portal` | 115.814 | 45.699 | 6.382 |
| `command_feedback_errors` | 110.894 | 45.816 | 6.594 |
| `block_use_swing_fence` | 111.777 | 45.832 | 6.549 |
| `dimension_teleport` | 87.398 | 44.119 | 6.551 |
| `fluid_nether` | 61.867 | 4.196 | 4.810 |

**모든 시나리오가 골든과 일치했다.** 즉 캐시 공유는 게임 동작을 바꾸지 않는다.

### 5.4 parity 전체 — 비데이터팩 643개

```
$env:SOULSHALE_SCENARIO_ALONE='skip'
$env:SOULSHALE_PROGRESS='1'
& 'C:\soulshale-target\release-fast\deps\parity-67d86dde2cd2a4be.exe' --nocapture fast_scenarios
```

| 항목 | 수정 전 | 수정 후 |
|---|---:|---:|
| 비데이터팩 643개 전체 | 1시간 제한 초과 ×2 (결과 유실) | **243.55 s** |
| 실패 | — | **0** |

`dimensions` 시나리오의 `build` 는 이제 대부분 4~10초다(수정 전 44~116초).
수정 전에는 8개 샤드를 8개 프로세스로 동시에 돌려도 1시간 안에 하나도 끝나지 않았다.

### 5.5 parity 전체 — 데이터팩 28개

```
$env:SOULSHALE_SCENARIO_ALONE='only'
$env:SOULSHALE_PROGRESS='1'
& 'C:\soulshale-target\release-fast\deps\parity-67d86dde2cd2a4be.exe' --nocapture fast_scenarios
```

| 항목 | 값 |
|---|---:|
| 데이터팩 28개 (직렬 `alone`) | **144.20 s** |
| 실패 | **0** |

시나리오당 4.4~13.7 s. `build` 는 2.1~2.7 s 로, 데이터팩 시나리오는 서버를 한 번에 하나만
띄우므로 디스크 경합이 없다.

### 5.6 합계

| 범위 | 시나리오 | 시간 | 실패 |
|---|---:|---:|---:|
| 비데이터팩 | 643 | 243.55 s | 0 |
| 데이터팩 | 28 | 144.20 s | 0 |
| **전체** | **671** | **387.75 s (6분 28초)** | **0** |

수정 전에는 같은 스위트가 1시간 제한에 두 번 걸려 **결과를 한 번도 얻지 못했다.**
이제 6분 28초에 전부 통과한다. §3 의 "참조 서버 차등 시험"을 돌릴 수 있는 상태가 됐다.

### 5.7 `dimensions` 시나리오 119개에서 병렬 검증이 실제로 일어났다

`worklog/19` §1 의 수정으로 `dimensions` 시나리오는 serial/parallel 두 번 기록한다.
이번 실행에서 119개 전부가 두 기록이 일치했고, 골든과도 일치했다.
즉 **헬퍼 스레드 3개로 틱 단계를 돌린 실행과 인라인 실행의 트레이스가 119개 시나리오
전부에서 같았다.** `worklog/11`·`worklog/17` 의 "헬퍼를 켜도 상태 해시가 같다"는 주장이
이제 parity 스위트로 뒷받침된다(단, 119개 `dimensions` 시나리오에 한해서).

---

## 6. 남은 것 — 서버 시작이 아직 45초 걸린다

수정 후에도 `dimensions` 시나리오의 **첫 파도** `build` 는 44~46초다. 두 번째 파도
(parallel 기록)는 6.4~6.6초로 7배 빠르다.

차이는 OS 파일 캐시다. 각 서버는 공유 캐시에서 바닐라 데이터팩 **9 886개 파일을 다시
읽고 파싱**한다(`net::prepare` → `soulshale_datapack::load_opened`). 6개 서버가 동시에
시작하면 디스크가 포화되어 45초가 걸리고, 캐시가 데워진 뒤에는 6.5초가 걸린다.
헤드리스 시나리오 3개가 아직 `ticks` 25.7초로 막히는 것도 같은 이유다.

이건 **서버의 틱 성능 결함이 아니라 하네스 비용**이다. 실제 서버는 시작할 때 한 번만
데이터팩을 읽는다. 다만 parity 스위트 입장에서는 119개 `dimensions` 시나리오 × 2회 =
238번의 데이터팩 로드가 남는다.

해결 후보(미구현):

1. `ServerBuilder` 가 미리 로드된 `LoadedPacks` 를 받게 한다 — 하네스가 한 번만 로드해
   모든 시나리오 서버가 공유한다. 가장 큰 효과, `soulshale-server` API 변경이 필요하다.
2. `dimensions` 시나리오의 동시 시작 수를 세마포어로 제한한다 — 총 작업량은 그대로지만
   디스크 포화를 피한다.
3. `load_opened` 결과를 프로세스 전역에 (경로, 데이터팩 집합) 키로 캐시한다 — 서버 코드
   변경이 가장 작지만, 반환값이 공유 가능한지 확인이 필요하다.

**아직 어느 것도 구현하지 않았다.** 1번이 정답일 가능성이 높지만, `Prepared` 가
`LoadedPacks` 를 어떻게 소유·변형하는지 확인하기 전에는 단정하지 않는다.

---

## 7. 이 문서의 수치 출처

| 수치 | 출처 |
|---|---|
| CPU 0.72코어 / 1.41코어, 바쁜 스레드 6개 | `Get-Process` 스레드별 `TotalProcessorTime` 20초 차분 |
| 스레드 상태 `Wait`/`UserRequest` | 같은 측정, `ProcessThread.ThreadState`/`WaitReason` |
| 시나리오별 build/ticks/합계 | `SOULSHALE_PROGRESS=1`, 샤드 1/16 |
| 임시 디렉터리 85개, cache 4 852~5 108 파일 | `Get-ChildItem $env:TEMP\soulshale-dimensions-*` |
| read 27.59 MB / other 104.21 MB / 20초 | `Win32_Process` `ReadTransferCount`/`OtherTransferCount` 차분 |
| 회귀 시험 2.33 s, 변이 33.53 s FAILED | `cargo test -p soulshale-test --lib` |
| 샤드 1/16 280.71 s → 60.62 s | 같은 실행 파일, 같은 샤드, 같은 환경변수 |
