# 18. 검증 도구 Windows 이식성 — xtask 컴파일 실패와 줄바꿈 비교 결함

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.11`, Minecraft 26.3, HEAD `7601fd01 Land release/beta.11`
목표 연결: §2(검증 도구·검증 사각지대 감사), §3(참조 서버 차등 시험·분기 커버리지), §9(퍼징), §10(성능 검증)

---

## 0. 왜 이 작업이 최우선이었나

검증자 피드백의 Critical §3 은 "참조 서버와의 차등 시험·분기 커버리지 분석이 없다"였다.
조사해 보니 **도구는 이미 전부 존재했다.** `crates/soulshale-test/` 에 시나리오 671개,
골든 677개, 데이터팩 139개, `parity-worlds.toml`, 그리고 `xtask` 에 `golden`/`parity
fuzz`/`parity soak`/`parity worlds`/`parity coverage`/`roundtrip`/`worldgen sweep`/
`light sweep`/`realclients`/`bench`/`loadtest` 가 구현되어 있다.

그런데 **이 호스트(Windows 11)에서 `xtask` 가 컴파일되지 않았다.** 즉 §3·§9·§10 의
검증 경로 전체가 이 환경에서 한 번도 실행될 수 없었다. "도구가 있다"와 "도구를 쓸 수
있다"는 다르다. 먼저 도구를 살린다.

---

## 1. 발견 1 — `xtask` 가 Windows 에서 컴파일되지 않는다

`cargo xtask parity coverage` 를 실행하자 컴파일 단계에서 5개 오류로 중단됐다.

```
error[E0433]: cannot find `unix` in `os`
  --> xtask\src\clean.rs:31:14   use std::os::unix::fs::MetadataExt;
  --> xtask\src\clean.rs:32:14   use std::os::unix::process::CommandExt;
  --> xtask\src\weak.rs:193:14   std::os::unix::fs::symlink(...)
error[E0599]: no method named `process_group` found for mutable reference `&mut Command`
  --> xtask\src\clean.rs:157:10
error[E0599]: no method named `blocks` found for struct `Metadata`
  --> xtask\src\clean.rs:497:26
```

`xtask` 는 단일 바이너리이므로 **한 파일이 깨지면 모든 명령이 깨진다.** `parity coverage`
뿐 아니라 `parity fuzz`·`parity soak`·`parity worlds`·`golden regen`·`golden bless`·
`worldgen sweep`·`light sweep`·`roundtrip`·`multiversion real-clients`·`bench`·`loadtest`·
`egg`·`config-docs` 가 모두 같은 이유로 실행 불가였다.

같은 저장소의 `roundtrip.rs`(655–665행)와 `version.rs`(379–381행)는 이미 `#[cfg(unix)]`
분기를 쓰고 있었다. `clean.rs`·`weak.rs` 만 빠져 있었다.

### 수정

| 위치 | Unix | Windows |
|---|---|---|
| `clean.rs` 자동 스윕 기동 | `nice -n 19` + `process_group(0)` | `DETACHED_PROCESS \| CREATE_NEW_PROCESS_GROUP \| IDLE_PRIORITY_CLASS` |
| `clean.rs` `disk_usage` | `meta.blocks() * 512` | `meta.len()` |
| `weak.rs` 캐시 링크 | `std::os::unix::fs::symlink` | `std::os::windows::fs::symlink_dir` |

`nice -n 19` 의 Windows 등가물은 `IDLE_PRIORITY_CLASS` 다. `process_group(0)` 의 등가물은
`CREATE_NEW_PROCESS_GROUP` 이고, `DETACHED_PROCESS` 가 콘솔을 떼어 준다. 세 플래그를
`CommandExt::creation_flags` 로 넘긴다.

`weak.rs` 의 `link_dir` 은 프로젝트 관례(`roundtrip.rs`)대로 `#[cfg(unix)]` /
`#[cfg(windows)]` / 그 외 오류의 3갈래로 나눴다.

---

## 2. 발견 2 — `date`·`kill` 명령 의존

컴파일은 되지만 Windows 에서 런타임에 실패하는 지점이다.

| 위치 | 용도 | Windows 에서 |
|---|---|---|
| `coverage.rs:430` | 정지한 기록 JVM 에 SIGTERM | `kill` 없음 → 스윕이 15분 정지 후에도 멈추지 않음 |
| `coverage.rs:226` | `--history` 타임스탬프 | `date` 가 cmd 내장이 되어 프롬프트 대기 |
| `bench.rs:519`, `bench.rs:1048`, `loadtest.rs:277`, `weak.rs:186` | 출력 디렉터리·브랜치 이름 | 같은 문제 |

`date` 는 `xtask/src/main.rs` 에 `utc_stamp(format)` 를 추가해 대체했다. `strftime` 의
`%Y %m %d %H %M %S %%` 만 지원하고, 알지 못하는 변환은 그대로 둔다(손실 없음). 내부의
`civil_from_unix` 는 Howard Hinnant 의 `civil_from_days` 를 0000-03-01 기수에서
1970-01-01 기수로 옮긴 것이다.

`kill` 은 `#[cfg(unix)]` 로 감싸고 Windows 에서는 `child.kill()` 로 대체했다. **동작
차이**: Unix 는 SIGTERM 이므로 종료 훅이 커버리지를 기록하지만, Windows 는 즉시 종료라
정지한 JVM 의 커버리지가 유실된다. 코드 주석에 명시했다.

---

## 3. 발견 3 — `egg::check` / `configdoc::check` 가 Windows 에서 항상 실패

`cargo test -p xtask` 가 `egg::tests::committed_egg_is_current` 에서 실패했다.

```
docs/configuration.md is out of date with the configuration schema; run `cargo xtask config-docs`
```

`docs/configuration.md` 와 `crates/soulshale-config` 는 **로컬 변경이 전혀 없었다.**
즉 HEAD 상태 그대로인데 실패한다.

원인은 줄바꿈이다.

- `configdoc::render()` 은 LF 로 텍스트를 만든다.
- `git config core.autocrlf` 가 `true` 이므로 체크아웃된 `docs/configuration.md` 는 CRLF 다
  (588줄, 103 994 바이트).
- `check` 는 `crate::read(...) != render()` 로 **바이트 비교**를 한다.

검증: `cargo xtask config-docs` 로 재생성하면 `git diff` 가 **비어 있고**(내용 동일),
작업 트리 파일이 LF 588줄·103 406 바이트가 된다. 바이트 차이는 정확히 588 = CRLF 개수.
`git checkout -- docs/configuration.md` 로 복원하면 다시 CRLF 588줄이 되고 시험이 다시
실패한다.

같은 결함이 `egg::check` 의 나머지 두 단계에도 있었다.

- `deploy/minecraft-versions.txt` vs `render_versions()` (`render_versions` 도 LF)
- 두 egg JSON vs `render(kind)`

`configdoc::check` 하나만 고치면 `egg::check` 가 **다음** 단계에서 다시 실패했다. 그래서
`main.rs` 에 공용 헬퍼를 두고 세 곳 모두에 적용했다.

```rust
pub fn normalize_newlines(text: &str) -> String { text.replace("\r\n", "\n") }
pub fn same_text(committed: &str, generated: &str) -> bool {
    normalize_newlines(committed) == normalize_newlines(generated)
}
```

이 결함의 의미는 크다. **Windows 에서는 커밋된 문서가 최신이든 아니든 `cargo xtask egg
--check` 와 그 시험이 항상 실패한다.** CI 가 Linux 에서만 돌면 영영 발견되지 않는다.

---

## 4. 검증

### 빌드

```
cargo build --package xtask    → EXIT=0
```

### 단위 시험

```
cargo test -p xtask            → 10 passed; 0 failed
```

기존 8개 + 신규 2개(`configdoc::tests`). 신규 시험:

- `crlf_checkout_is_current` — `render()` 의 CRLF 사본이 `same_text` 를 통과하고, LF 사본과
  바이트로는 다르다.
- `a_changed_reference_is_not_current` — 실제 내용 차이는 여전히 걸린다.
- `civil_from_unix_matches_known_timestamps` — epoch, 1e9초, 2024 윤일 경계
  (02-29 23:59:59 → 03-01 00:00:00), 2100 비윤년 경계, 2038 32비트 오버플로 지점.
- `utc_stamp_formats_every_field` — 세 레이아웃의 길이, `%%` 이스케이프, 미지 변환 보존.

### 변이 시험

| 변이 | 검출한 시험 |
|---|---|
| `same_text` 를 `committed == generated` 로 되돌림 | `configdoc::tests::crlf_checkout_is_current` FAILED, `egg::tests::committed_egg_is_current` FAILED |
| `civil_from_unix` 의 `z = days + 719_468` → `719_469` | `profile_guard_tests::civil_from_unix_matches_known_timestamps` FAILED (`(1970,1,2,…)` vs `(1970,1,1,…)`) |

변이 상태 7 passed / 3 failed, 되돌린 뒤 10 passed. **두 수정 모두 시험이 실제로 지킨다.**

---

## 5. 미해결·알려진 한계

- **`weak.rs` 는 여전히 Linux 전용이다.** `allowed_cpus()` 가 `/proc/self/status` 의
  `Cpus_allowed_list` 를 읽고, 봇 기동에 `taskset -c` 를, 종료에 `kill -9` 를 쓴다.
  컴파일은 되지만 Windows 에서 실행하면 `/proc/self/status` 읽기에서 실패한다. 이 명령은
  SSH 로 약한 원격 머신을 쓰는 용도라 이번 범위 밖으로 두었다. **숨기지 않고 기록한다.**
- **`roundtrip.rs` 의 `link()` 은 Windows 에서 의도적으로 오류를 반환한다**
  ("symbolic links need a Unix system"). 설계된 동작이며 바꾸지 않았다.
- **`clean.rs` 의 `disk_usage` 는 Windows 에서 블록 계정이 없다.** `meta.len()` 을 쓰므로
  실제 디스크 점유보다 작게 나올 수 있다(스파스 파일·클러스터 슬랙). 스윕의 예산 판단에만
  쓰이는 값이라 허용했다.
- **`coverage` 의 Windows 정지 경로는 커버리지를 유실한다.** 15분 정지한 JVM 을 강제 종료하면
  그 JVM 의 `.exec` 가 남지 않는다. Unix 는 SIGTERM 종료 훅으로 보존한다.

---

## 6. 이 수정으로 열린 것

`xtask` 가 Windows 에서 빌드되므로 다음이 **처음으로 이 호스트에서 실행 가능**해졌다.

- `cargo xtask parity coverage` — 바닐라 jar 에 JaCoCo 를 붙여 671개 시나리오가 바닐라
  코드의 어느 부분을 실행하는지 영역별로 측정 (§3 "참조 서버의 분기 및 실행 경로 커버리지")
- `cargo xtask parity fuzz` / `parity soak` / `parity worlds` (§3 차등 퍼징, 장시간 추적,
  실제 월드 비교)
- `cargo xtask golden regen` / `bless` (26.3 서버 jar 확보 후)
- `cargo xtask worldgen sweep` / `light sweep` / `roundtrip`

실행 결과는 §7 이하에 이어서 기록한다.
