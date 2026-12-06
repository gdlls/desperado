# 21. 남은 Unix 전용 캐시 심링크 2곳 — 명령 서버와 `initial_spawn`

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.11`, Minecraft 26.3, HEAD `7601fd01 Land release/beta.11`
목표 연결: §3(참조 서버 차등 시험), §9(장애·자원 고갈), §13(검증 없이 완료 보고 금지)

`worklog/20` 은 `server_world.rs` 의 Unix 전용 캐시 심링크를 `ServerBuilder::cache_dir()` 로
바꿔 parity 671개를 1시간 초과 → 387.75 s 로 줄였다. 그런데 **같은 결정이 두 곳 더 남아
있었다.** 저장소 전체에서 `symlink` 를 grep 한 결과다.

| 위치 | 대상 | Windows 에서의 동작 |
|---|---|---|
| `crates/soulshale-test/src/game_world.rs:334` | 헤드리스 명령 서버 | 프로세스마다 바닐라 팩 재다운로드·재추출 |
| `crates/soulshale-test/tests/initial_spawn.rs:46` | 통합 시험 2개 | 시험마다 재다운로드·재추출 |
| `xtask/src/version.rs:379` | `version update` 의 워크트리 | 링크를 만들지 않음(아래 §5) |

---

## 1. 증상 — 헤드리스 명령 서버

`game_world.rs` 의 `command_server()` 는 `command` 액션을 쓰는 헤드리스 시나리오가 빌리는
서버다. `OnceLock` 이므로 **프로세스당 한 번**만 기동한다. `worklog/20` 의 238회 재다운로드와
달리 횟수는 1회지만, 프로세스마다 반복된다.

```rust
#[cfg(unix)]
std::os::unix::fs::symlink(&cache, dir.join("cache")).expect("link the pack cache");
```

Windows 에서는 이 줄이 컴파일되지 않으므로 `dir/cache` 가 없고, `ServerBuilder` 는
`ensure_vanilla_pack` 로 Mojang 서버 jar 를 받아 9 886개 파일을 풀어낸다.

## 2. 수정

`server_world.rs` 와 같은 방식으로 링크를 없애고 캐시 경로를 직접 넘긴다.

```rust
let mut builder = soulshale_server::ServerBuilder::new(&dir);
builder
    .vanilla_pack(soulshale_server::VanillaPack::Download)
    .network(false)
    .cache_dir(&cache);
```

`initial_spawn.rs` 도 동일하다. `initial_spawn` 은 `vanilla` / `paper` 두 프로필로 서버를
띄우고 `level.dat` 의 스폰을 읽으므로, Windows 에서는 **시험마다** 팩을 다시 받은 셈이었다.

추가로 `initial_spawn` 에 회귀 단언을 넣었다. 이 시험은 원래 통과 여부만으로 결함을 잡지
못했다(팩을 다시 받아도 결과는 같으므로).

```rust
assert!(
    !dir.join("cache").exists(),
    "the server directory has no Vanilla pack cache of its own: {}",
    dir.display()
);
```

## 3. 검증

| 항목 | 결과 |
|---|---|
| `cargo test -p soulshale-test --lib` | **6 passed / 0 failed**, 2.15~2.45 s |
| `cargo test -p soulshale-test --test initial_spawn` | **2 passed / 0 failed**, 2.17 s |
| `cargo check -p soulshale-test --all-targets` | EXIT=0 |

새 회귀 시험: `game_world::tests::the_command_server_shares_the_vanilla_pack_cache`.

### 3.1 변이 시험

| 변이 | 결과 |
|---|---|
| `game_world.rs` 의 `.cache_dir(&cache)` 제거 | **FAILED** — `the command server directory has no cache of its own: ...\soulshale-scenario-27144`, 21.26 s |
| `initial_spawn.rs` 의 `.cache_dir(&cache)` 제거 | **FAILED 2/2** — `the server directory has no Vanilla pack cache of its own: ...\soulshale-initial-spawn-{paper,vanilla}-34860`, 30.35 s |

### 3.2 성능

| 측정 | 수정 전 | 수정 후 | 배율 |
|---|---:|---:|---:|
| `soulshale-test --lib` 전체(6 시험) | 21.26 s | 2.15 s | **9.9×** |
| `initial_spawn` 2 시험 | 43.02 s | 3.62 s | **11.9×** |

두 수치 모두 **같은 바이너리에서 `.cache_dir(&cache)` 한 줄만 되돌린** 변이 실행과 비교한
것이다(작업량 동일, 순서 편향 없음). `initial_spawn` 의 43.02 s 는 팩을 두 번 받은 값이다.

## 4. 남은 문제

- **parity 전체 실행 시간은 변하지 않는다.** `command_server()` 는 프로세스당 한 번이고
  `initial_spawn` 은 parity 스위트에 들어 있지 않다. 이 수정은 "Windows 에서 도구를 돌릴
  때마다 생기는 낭비"를 없앤 것이지 parity 387.75 s 를 줄인 것이 아니다.
- 헤드리스 명령 서버가 실제로 시나리오에서 쓰이는지는 확인하지 않았다. 쓰이지 않는다면
  `command_server()` 는 아예 기동되지 않아 수정은 무해하지만 이득도 없다.

## 5. 고치지 않은 것 — `xtask/src/version.rs`

```rust
let link = dir.join("target/vanilla");
if !link.exists() {
    std::fs::create_dir_all(dir.join("target"))?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("target/vanilla"), &link)?;
}
```

`cargo xtask version update` 가 만드는 git 워크트리의 `target/vanilla` 링크다. Windows 에서는
조용히 건너뛰므로 워크트리가 바닐라 jar 를 **자기 것으로 다시** 받는다. 정확성은 유지되고
느려지기만 한다. `weak.rs::link_dir` 처럼 `std::os::windows::fs::symlink_dir` 를 시도하고
실패하면 계속 진행하는 수정이 가능하지만, 이 경로는 git 워크트리와 버전 전환 전체를 돌려야
검증할 수 있고 우선순위가 낮아 **손대지 않았다.** 미해결로 남긴다.

## 6. 관련 파일

- `crates/soulshale-test/src/game_world.rs` — `command_server()` 의 `.cache_dir(&cache)`,
  `#[cfg(test)] mod tests` 추가.
- `crates/soulshale-test/tests/initial_spawn.rs` — `.cache_dir(&cache)` + 회귀 단언.
- `crates/soulshale-server/src/server.rs` — `ServerBuilder::cache_dir()` (`worklog/20`).
