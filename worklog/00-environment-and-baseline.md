# 00 — 환경 및 기준선

기록 시작: 2026-12-05 (KST)

## 대상 저장소

- 경로: `C:\Users\ghdrl\Documents\코딩\Desperado\soulshale`
- 브랜치: `main`, HEAD `7601fd01 Land release/beta.11`
- 버전: `0.1.0-beta.11`, 대상 Minecraft 26.3
- 작업 트리: 변경 없음(클린) 상태에서 시작

## 코드 규모 (`.rs` 기준)

| 크레이트 | 파일 | 줄 |
|---|---:|---:|
| soulshale-game | 535 | 271,201 |
| soulshale-server | 207 | 85,892 |
| soulshale-worldgen | 179 | 73,154 |
| soulshale-plugin-host | 83 | 26,589 |
| soulshale-bedrock | 57 | 25,025 |
| soulshale-protocol | 50 | 18,450 |
| soulshale-storage | 32 | 16,501 |
| soulshale-test | 35 | 15,901 |
| soulshale-abi | 46 | 14,371 |
| soulshale-plugin | 38 | 14,632 |
| soulshale-multiversion | 21 | 11,773 |
| soulshale-world | 26 | 10,976 |
| soulshale-proxy | 29 | 9,146 |
| soulshale-command | 23 | 8,439 |
| soulshale-plugin-v1 | 18 | 8,171 |
| soulshale-config | 10 | 6,279 |
| soulshale-net | 19 | 6,283 |
| soulshale-chunk | 17 | 5,184 |
| soulshale-datagen | 8 | 4,568 |
| soulshale-light | 9 | 3,540 |
| soulshale-base | 19 | 3,098 |
| soulshale-datapack | 6 | 2,316 |
| soulshale-nbt | 9 | 2,145 |
| soulshale-data | 7 | 826 |
| soulshale-macros | 2 | 272 |
| soulshale (bin) | 9 | 1,664 |

합계 약 60만 줄. 이미 SoA 엔티티 저장소, 타일 지역 병렬 모드, 팔레트 청크, 배치 인코딩 등
성숙한 최적화가 들어가 있다. 따라서 "문서상 주장"이 아니라 **실측 기반**으로만 개선을 채택한다.

## 빌드 환경

- 호스트: Windows 11 (10.0.26300 x64), 8 논리 코어, 31.6 GiB RAM
- 툴체인: `rust-toolchain.toml` = 1.99.0 (`cargo 1.99.0`, `rustc 1.99.0`)
- JDK: Temurin 25.0.3.9 (`JAVA_HOME` 설정됨)
- MSVC: `cl.exe` 사용 가능
- `nasm` 2.16.03 (WinLibs, `mingw64\bin`), `cmake` (동일 경로)
- 바닐라 데이터 캐시: `%LOCALAPPDATA%\soulshale\vanilla-data` — 2026-12-05 49초 만에 추출 성공
  (Mojang 서버 jar → `soulshale-datagen` 파이프라인)

## 발견한 환경 제약: 비ASCII 작업 경로

**증상** — `cargo build --profile release-fast` 가 `aws-lc-sys` 빌드 스크립트에서 실패:

```
NASM failed for .../crypto/chacha/chacha-x86_64.asm:
-----
-----
-----
```

stdout/stderr 가 모두 비어 있어 원인이 드러나지 않는다.

**원인** — `aws-lc-sys` 의 `execute_command` 는 `Command::new("nasm")` 스폰 실패와
nasm 의 비정상 종료를 구분하지 않고, 스폰 실패 시 stdout/stderr 를 빈 문자열로 둔다.
실제 실패는 nasm 의 종료 코드 1이었고, 원인은 **출력 경로의 한글 문자**였다.

재현(수동):

```
nasm -f win64 -o "C:\Users\ghdrl\Documents\코딩\Desperado\nasmtest\a.obj" ...  -> fatal: unable to open output file
nasm -f win64 -o "C:\Users\ghdrl\AppData\Local\Temp\nasmtest\a.obj"    ...  -> exit 0
```

WinLibs 의 MinGW nasm 은 ANSI(코드 페이지 949) API 로 파일을 열기 때문에
비ASCII 경로에 쓰지 못한다. 작업 디렉터리가 `...\Documents\코딩\...` 이므로
`target/` 아래 모든 출력이 영향을 받는다.

**대응** — 소스는 그대로 두고 빌드 산출물만 ASCII 경로로 분리한다.

```
CARGO_TARGET_DIR=C:\soulshale-target
```

저장소 파일(`.cargo/config.toml` 등)은 변경하지 않았다. 이 값은 이 작업 환경에서
모든 `cargo` 호출에 동일하게 지정해야 한다.

**대안으로 시도했으나 실패한 방법**

| 시도 | 결과 |
|---|---|
| `AWS_LC_SYS_NO_ASM=1` | `cmake_builder.rs` 가 `OPT_LEVEL != 0` 에서 panic ("only allowed for debug builds"). `dev` 프로파일에서만 유효 |
| `AWS_LC_SYS_PREBUILT_NASM=1` | `builder/prebuilt-nasm` 가 비어 있어 무효 |
| PATH 앞에 `nasm.cmd` 셰임 | Rust `Command::new("nasm")` 가 `.cmd` 를 해석하지 않아 미사용 |

**남은 위험** — 다른 빌드 스크립트/도구가 같은 비ASCII 경로 문제로 실패할 수 있다.
실패가 나오면 동일 원인(ANSI API + 한글 경로)을 먼저 의심한다.

## 측정 원칙 (작업 중 확정, 2026-12-05)

`worklog/03` 에서 **같은 코드가 시간대에 따라 약 25% 흔들리는 것**을 확인했다.
연달아 측정한 두 빌드의 차이는 그 흔들림보다 클 수도 작을 수도 있다.
그래서 이후 모든 성능 비교는 다음 절차를 따른다.

1. 개선 후 빌드와 기준선 빌드를 **별도 실행 파일**로 만든다.
2. 각 실행 파일을 **한 번씩 워밍업** 실행한다.
3. **교대(paired) 실행**으로 N짝을 잰다. 짝 안에서 두 빌드가 같은 조건을 쓴다.
4. 짝별 배율과 전체 중앙값을 함께 보고한다. 한쪽만 유리한 짝이 있으면 그대로 적는다.
5. **대조군을 함께 잰다.** 변경이 절대 영향을 줄 수 없는 시나리오를 같은 순서로 재서
   편향을 잰다. `worklog/13` 에서 브레인을 전혀 쓰지 않는 cow 가 1.014× 를 보였고,
   이는 +1.4 % 의 체계적 편향이었다. 이 대조군이 없었으면 villager 의 1.020× 를
   실제 이득으로 잘못 보고했을 것이다.
6. 짝 안에서 **실행 순서도 교차**시킨다(ABBA). 한쪽이 항상 뒤에 오면 순서 편향이
   그대로 결과에 섞인다. `worklog/13` 의 단일 실행 비교에서는 브레인을 쓰지 않는
   zombie·cow 조차 +7~8 % 가 나왔었다.

**`Instant::now()` 계측은 호출 수백만 회가 되면 측정 대상을 덮는다.** 한 번의 래핑이
20–40 ns 를 더한다. `worklog/13` 에서 `node_copy` 를 1 004만 회 감쌌을 때 나온 400 ms 는
`node_copy` 의 비용이 아니라 계측기의 비용이었다. **호출 횟수만** 오버헤드 없이 믿을 수
있고, 나노초 누적값을 비율 근거로 쓰면 안 된다.

**마이크로 벤치마크는 원래 코드의 형태를 정확히 재현해야 한다.** `worklog/13` 의 첫
버전은 필터가 거의 항상 거짓이어서 O(n²) 가 발현되지 않았고, 실제 10–104× 를
1.6–2.2× 로 잘못 쟀다. 재현 여부는 변이 시험으로 확인한다.

기준선 빌드를 만들 때 `git stash push -- <파일>` 은 **시험·벤치마크 코드까지 되돌린다.**
벤치마크를 유지하려면 구현 본문만 수동으로 되돌린 뒤 빌드해야 한다
(`worklog/05` 의 `recheck_open` 기준선 측정에서 이 실수를 했고 수동 편집으로 해결했다).

**결과가 없으면 보고하지 않는다.** 추정치는 "추정"이라고 쓰고, 측정하지 않은 것은
"미측정"이라고 쓴다. `worklog/04` 는 이 원칙으로 후보를 기각한 기록이다.

## 다음 단계

1. `CARGO_TARGET_DIR=C:\soulshale-target` 로 `release-fast` 전체 빌드 완료 확인
2. 테스트 실행 경로 확인 (`cargo nextest` 또는 `cargo test`, dev 프로파일 + `AWS_LC_SYS_NO_ASM=1`)
3. 기준선 성능 측정 방법 확정 (`tools/loadbot`, `tools/microbench`, 서버 틱 로그)
4. 틱 프로파일로 실제 병목 확인 후 개선 후보 선정
