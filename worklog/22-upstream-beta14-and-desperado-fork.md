# 22. 상류 beta.14 따라잡기 · Windows 헤더 시험 결함 · Desperado 포크 분리와 브랜딩

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.14` (머지 완료), Minecraft 26.3
목표 연결: §2(전수 감사), §3(참조 서버 차등 시험), §12(라이선스·출처), §13(검증 없이 완료 보고 금지)

---

## 1. 상류 따라잡기 (beta.11 → beta.14)

`git fetch origin --tags --prune` 결과 우리 체크아웃(`7601fd01`, beta.11)과 `origin/main`
(`55bb77a0`, beta.14) 사이에 **285 커밋, 701 파일** 차이가 있었다.
`git merge-base --is-ancestor HEAD origin/main` 이 0 을 돌려주므로 우리 HEAD 는 상류의 조상이고,
순수 fast-forward 가 가능한 상태였다.

새 태그는 `v0.1.0-beta.12+mc26.3`, `v0.1.0-beta.13+mc26.3`, `v0.1.0-beta.14+mc26.3`.

| 릴리스 | 주요 내용 |
|---|---|
| beta.12 | 소멸 플레이어 격리, 증분 백업 + S3, `/soulshale lag`, 터널 릴레이, 블록 로그·롤백 |
| beta.13 | Bukkit 0.1.22, Iris 시드 유지, 플러그인 월드 생성기 실패 격리, Windows `/soulshale config set`·`tunnel on` 수정 |
| beta.14 | Simple Voice Chat 근접 음성, `/soul trim`·`undo`, `/soul schedule`, `/soul fork`, `paper` 프로필 기본 타일 모드, 다수 접속 시 청크 전송 멀티코어 |

### 1.1 머지 방식

로컬 브랜치 `work/beta14-follow` 를 만들고 우리 작업(worklog 00–21)을 커밋 `0228b7f5` 로 고정한
뒤 `git merge origin/main --no-edit` 로 머지했다. **푸시는 하지 않았다.** 겹친 21개 파일 중
14개는 자동 병합, 7개는 충돌이었다.

| 파일 | 해결 |
|---|---|
| `crates/soulshale-test/tests/initial_spawn.rs` | 상류의 `new_world` + `start` 분리 채택, 캐시 공유를 `start()` 로 이동 |
| `crates/soulshale-server/src/net.rs` | 상류 `VanillaRoot`(`Running`/`Ready`, `wait()`) 채택 + 우리 `cache: &Path` 유지 |
| `crates/soulshale-server/src/hardware.rs` | 우리 `cache` 인자 + 상류 weak 하드웨어 메모리 블록 |
| `crates/soulshale-server/src/server.rs` | 우리 `cache_dir()` 와 상류 `adopt()` 공존, `plugins::load` 시그니처 맞춤 |
| `crates/soulshale-storage/src/region.rs` | 상류 `write_atomic`/`stale_external`/`drop_external` + worklog 07 의 순서 수정 유지 |
| `crates/soulshale-net/src/outbound.rs` | 상류 `charge(len)` + 우리 `ENTRY_COST`. `Urgent` 본문은 `Wake` 항목에 실리므로 `ENTRY_COST` 를 따로 더하지 않음 |
| `crates/soulshale-game/src/block/container.rs` | **상류가 우리 최적화를 되돌린 곳.** 섹션 인덱스(worklog 05, 48×) 유지 + 상류 의미(`plugin_open` 카운트, `unseen()` 스킵) 채택 |

머지 커밋 `361d7473`. 검증: `cargo check --workspace --all-targets` **EXIT=0, 275 s**.

---

## 2. 실제 결함 — Windows 에서 `soulshale-abi` 헤더 시험이 항상 실패한다

### 2.1 증상

`cargo test --workspace --lib` 이 `soulshale_abi` 에서 멈췄다.

```
test cheader::tests::header_is_current ... FAILED
include/soulshale.h is out of date; SOULSHALE_BLESS=1 cargo test -p soulshale-abi
```

### 2.2 원인

ABI 정의가 바뀐 게 아니다. `crates/soulshale-abi` 는 상류 `55bb77a0` 과 **바이트 단위로 동일**하고
(`git diff --stat 55bb77a0 HEAD -- crates/soulshale-abi` 가 비어 있다), 커밋된 헤더 blob 도
`ef4911f6` 그대로다.

`cheader::tests::header_is_current` 는 `render()` 가 만든 문자열과 `include/soulshale.h` 를
**바이트 단위로** 비교한다. `render()` 는 LF 를 만들고, `core.autocrlf=true` 인 Windows 체크아웃은
이 파일을 CRLF 로 smudge 한다.

| 대상 | 크기 | LF | CRLF |
|---|---|---|---|
| 디스크의 `include/soulshale.h` (수정 전) | 357 592 B | 13 175 | 13 175 |
| 커밋된 blob `ef4911f6` | 344 417 B | 13 175 | 0 |

즉 **상류는 Windows 체크아웃에서 이 시험이 무조건 깨진다.** Linux 에서만 개발하는 한 드러나지 않는다.

### 2.3 수정

`.gitattributes` 에 한 줄을 추가했다.

```
crates/soulshale-abi/include/soulshale.h text eol=lf
```

`git check-attr text eol -- crates/soulshale-abi/include/soulshale.h` →
`text: set`, `eol: lf`. 이미 CRLF 로 체크아웃된 파일은 git 가 "변경 없음"으로 보고 다시 쓰지
않으므로 그 파일 하나만 LF 로 다시 썼다. **헤더 내용 자체는 바뀌지 않았다**(blob `ef4911f6` 유지).

### 2.4 검증

```
cargo test -p soulshale-abi --lib
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

커밋 `43b31788`.

---

## 3. GitHub 저장소 분리

사용자 지시: "Paper 와 Purpur, Leaf 같은 관계로, 우리 이름은 Desperado, 따로 깃 저장소를 만들어서
거기서 진행."

| 항목 | 값 |
|---|---|
| 저장소 | `https://github.com/gdlls/desperado` (public) |
| `origin` | `https://github.com/gdlls/desperado.git` |
| `upstream` | `https://github.com/hthoene/soulshale.git` (기존 `origin` 을 개명) |
| 기본 브랜치 | `main` (`work/beta14-follow` 를 개명, 상류 `main` 은 `upstream/main`) |
| 첫 푸시 | `43b31788` |

상류 따라가기는 앞으로 `git fetch upstream && git merge upstream/main`.

---

## 4. Desperado 브랜딩

### 4.1 범위 (사용자 확인)

Purpur 가 서버 브랜드와 jar 이름은 자기 것이지만 플러그인 API 는 `paper-api` 를 그대로 쓰는
구조를 그대로 따른다.

| 바꾼 것 | 유지한 것 |
|---|---|
| 프로젝트 이름, 저장소, README/NOTICE/docs | 크레이트 이름 `soulshale-*` (패키지 이름, `-p soulshale`) |
| 실행 파일 `desperado`, `desperado-gnu`, `desperado-x86-64-v3`, `desperado-proxy` | 플러그인 ABI 심볼 |
| 서버 표시 이름(버전 문자열, 터널 software, 프록시 info, 프로파일러 리포트) | 설정 키, `soulshale.toml`, `SOULSHALE_*` 환경 변수 |
| 릴리스 아티팩트 이름 `desperado-<version>-mc<mc>-…` | `/soulshale` 명령과 그 출력 |
| Docker 이미지 경로 `/desperado`, Pterodactyl egg 이름·설명·이미지 저장소 | 월드 포맷 이름 `soulshale`, 데이터 디렉터리 `level/soulshale/`, `~/.cache/soulshale` |
| `size-baseline.toml` 의 `[release]` 키 | `Cargo.toml` 의 `authors`/`homepage`/`repository` (귀속) |

### 4.2 변경 파일 (내용 변경 47개)

`git diff --name-only` 기준 47개. `deploy/minecraft-versions.txt` 는 `cargo xtask egg` 가 다시 썼지만
내용 diff 가 비어 있어(`git status` 에만 EOL 차이로 표시) 47개에 넣지 않았다. 이 worklog 까지
포함하면 커밋에 실리는 파일은 48개다.

- 코드: `crates/soulshale/{Cargo.toml,src/{main,runtime,cpu,health,license,alloc}.rs}`,
  `crates/soulshale-proxy/{Cargo.toml,src/{admin,config}.rs}`,
  `crates/soulshale-server/src/{server,tunnel,profiler}.rs`,
  `crates/soulshale-config/src/{rule,catalogue}.rs`
- xtask: `docker.rs`, `size.rs`, `realclients.rs`, `devenv.rs`, `weak.rs`, `roundtrip.rs`,
  `robustness.rs`, `loadtest.rs`, `bench/measure.rs`, `egg.rs`
- 릴리스·설치: `.github/workflows/{release,docker,nightly}.yml`, `Dockerfile`,
  `scripts/release/{package.sh,meta.sh,all-platforms.sh,README.txt,sign-windows.ps1,third-party-licenses.py}`,
  `scripts/docker/{entrypoint.sh,THIRD-PARTY-IMAGE.txt}`, `scripts/install.sh`,
  `size-baseline.toml`
- 문서·생성물: `README.md`, `NOTICE`, `docs/{development,proxy,plugins,configuration}.md`,
  `deploy/pterodactyl/egg-soulshale{,-simple}.json`, `deploy/minecraft-versions.txt`

`[[bin]] name = "desperado"` 를 추가해 **패키지 이름은 `soulshale` 그대로** 두고 실행 파일만
바꿨다. 그래서 `-p soulshale`, `Cargo.lock`, 내부 참조는 손대지 않았다.

### 4.3 검증

| 검사 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | **EXIT=0** (16 s) |
| `cargo build -p soulshale` | **EXIT=0** (33 s) |
| 생성된 실행 파일 | `C:\soulshale-target\debug\desperado.exe` (83 977 728 B), `soulshale.exe` 없음 |
| `desperado --version` | `Desperado 0.1.0-beta.14 (Minecraft 26.3, 43b3178)` |
| `desperado --help` 첫 줄 | `Usage: desperado [command] [options]` |
| `cargo xtask egg` 후 `egg --check` | **EXIT=0** |
| `cargo xtask config-docs --check` | **EXIT=0** |
| 남은 `soulshale.exe` / `soulshale-gnu` / `soulshale-x86-64-v3` / `release/soulshale` 참조 | **0건** (grep) |

`desperado --version` 둘째 줄은 `by Hannes Thöne, https://soulshale.org, licensed under
Apache-2.0` 이다. 포크의 귀속으로서 의도한 것이지만, Desperado 자체 사이트가 생기면 바뀐다.

---

## 5. 미검증 · 남은 문제 (숨기지 않는다)

1. **릴리스 파이프라인 전체 미검증.** `.github/workflows/release.yml`, `docker.yml`, `nightly.yml`,
   `Dockerfile`, `scripts/release/*`, `scripts/install.sh`, `scripts/release/sign-windows.ps1` 는
   텍스트 치환만 했고 **한 번도 실행하지 않았다.** 이 환경에는 CI 가 없다.
2. **Docker Hub 이미지 없음.** `xtask/src/egg.rs` 의 `REPOSITORY` 를 `gdlls/desperado` 로 바꿨지만
   그 저장소는 아직 없다. egg 를 실제로 쓰려면 이미지를 올리고 릴리스 워크플로에
   `DOCKERHUB_USERNAME`/`DOCKERHUB_TOKEN` 을 넣어야 한다.
3. **Windows 코드 서명.** `sign-windows.ps1` 은 상류의 Certum 인증서와 TOTP секре트를 전제로 한다.
   포크에는 그 비밀이 없으므로 릴리스는 서명 없이 나간다.
4. **손대지 않은 상류 운영 인프라.** `scripts/release/publish.sh`(상류 웹사이트 저장소 전제),
   `scripts/testserver/*`(`/opt/soulshale/<port>/soulshale` 로 빌드 산출물을 옮김),
   `xtask/src/bench/*` 의 서버 식별자 `"soulshale"`(원격 벤치 프로토콜), `benchmarks/` 결과 JSON.
   테스트 서버·원격 벤치 장비는 이 환경에 없고, 바꾸면 돌아가는 인프라가 깨진다.
5. **parity 671 시나리오 회귀 미실행.** beta.14 머지와 브랜딩 이후 아직 한 번도 돌리지 않았다.
6. **단위 시험 전체 미완.** `soulshale-abi` 는 고쳤지만 `--no-fail-fast` 로 워크스페이스 전체를
   다시 돌려야 나머지 크레이트의 상태를 안다.
7. **GitHub 이슈 5건 미해결.** #14(엔드 크리스탈 불 방향)와 #6(보트 하차)은 결함 위치까지
   찾았고, #13/#12/#8 은 조사 전이다. 어느 것도 아직 고치지 않았다.
   - #14: `crates/soulshale-game/src/mob/boss/dragon/crystal.rs:197-210` 의 `tick_crystal` 이
     `BaseFireBlock.getState` 의 소울 파이어 분기만 구현하고 일반 불은 `ids::FIRE.default_state()`
     를 쓴다. 저장소에 이미 있는 `crate::block::place::base_fire_state(level, pos)`
     (`block/place/functional.rs:332`)가 정확한 구현이므로 교체 후보가 유력하다. **바닐라 확인은
     아직 하지 않았다.**
   - #6: `crates/soulshale-game/src/riding/dismount.rs:242-273` 에서 `below` 가 물이면
     unconditionally `fallback`(보트 상단 중앙)으로 떨어진다.
8. **브랜딩 변경은 이 worklog 와 같은 커밋으로 올린다.** 그 뒤 남는 것은 §5 의 1–7 이다.

---

## 6. 수치 요약

| 항목 | 값 |
|---|---|
| 상류와의 격차 | 285 커밋 / 701 파일 |
| 머지 충돌 | 7개 파일 (14개 자동 병합) |
| `cargo check --workspace --all-targets` | EXIT=0, 275 s (머지 후) / 16 s (브랜딩 후) |
| `soulshale-abi` 헤더 시험 | FAILED → ok (4 passed) |
| 브랜딩 변경 파일 | 내용 47개 (+ 이 worklog) |
| 남은 구 실행 파일명 참조 | 0건 |
