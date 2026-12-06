# 36. Bulk 티어 parity — 미실행 블로커 해소와 디버전스 틱 이동

`worklog/33` 이래로 남아 있던 "Bulk 티어 parity 미실행 — 골든 캐시 필요" 블로커를 풀었다.
**엔진 코드는 바뀌지 않았다.** 바뀐 것은 디버전스 선언 1줄과 이 문서뿐이다.

## 1. 목적

검증자 Critical §3(참조 서버 차등 시험)의 남은 항목 중 하나가 Bulk 티어 미실행이었다.
Bulk 티어는 `#[ignore]` 로 걸려 있고 야간에 골든 캐시와 함께 돌도록 설계되어 있다.

## 2. 실제 규모 — 이전 기록의 정정

`worklog/33` 까지의 기록은 "Bulk 티어 parity 126개 미실행"이었다. **이 숫자는 틀렸다.**

```
scenario files: 703
bulk tier: 1
mob_raid_first_wave.json
```

`xtask/src/golden.rs:197` 가 시나리오 JSON 의 `"tier"` 필드로 티어를 가른다. `tier` 가 `bulk` 인
시나리오는 **703개 중 1개**다. 나머지 702개가 fast 티어이고, `worklog/33` 의 697 시나리오는 그
fast 티어의 실행 결과다.

## 3. 환경 결함 — `libraries/` 누락

`cargo xtask golden regen --bulk` 가 처음에 실패했다.

```
error: ...\soulshale\target/vanilla\26.3\libraries: 지정된 경로를 찾을 수 없습니다. (os error 3)
```

원인은 `xtask/src/golden.rs:625-651` 의 `vanilla_work` 였다. 이 함수는
`versions/26.3/server-26.3.jar` 가 **없을 때만** 번들러를 돌려 `libraries/` 를 푼다. 그런데
작업 디렉터리에는 `server.jar`(62 MB)와 `versions/26.3/server-26.3.jar`(26 MB)는 있고
`libraries/` 는 없었다. 즉 번들러가 끝까지 돌지 않은 상태가 남아 있었다. 그 상태로는
`harness()` 의 `collect_jars(&work.join("libraries"), …)`(`golden.rs:665`)가 실패한다.

**해결**: `vanilla_work` 가 하려는 일을 수동으로 한 번 실행했다.

```
cd target/vanilla/26.3
java -DbundlerMainClass=net.minecraft.data.Main -jar server.jar --help
```

netty, fastutil, jna, log4j, joml, slf4j 등이 `libraries/` 로 풀리고 EXIT 0.
`vanilla_work` 의 조건은 그대로이므로 **저장소 코드는 고치지 않았다.**

> PowerShell 주의: `-DbundlerMainClass=net.minecraft.data.Main` 을 따옴표 없이 주면 PowerShell 이
> 인자를 쪼개서 `ClassNotFoundException: /minecraft/data/Main` 이 나온다. `'-D…'` 로 인용해야 한다.

## 4. 골든 기록

```
cargo xtask golden regen --bulk
goldens: recording 1 bulk scenarios golden(s)
scenario: …\scenarios\mob_raid_first_wave.json
       -> …\target\goldens\26.3-33680f5f2ac3-h2\scenarios\mob_raid_first_wave-52876bbec5ce.json (6924 ms)
goldens: all current
EXIT=0
```

바닐라 서버가 실제로 떴고(진행 과제 1866개 로드, `random_tick_speed`/`spawn_mobs`/`advance_time`/
`advance_weather` 를 0·false 로, 6000틱 설정, `steve` 로그인, 블록 변경, Bad Omen → Raid Omen,
`steve was slain by Vindicator`) 시나리오를 기록했다.

## 5. Bulk 티어 실행 — 디버전스 틱 이동

```
cargo test -p soulshale-test --profile release-fast --test parity -- --ignored bulk_scenarios
```

**첫 실행은 실패했다.** 하네스 메시지:

```
mob_raid_first_wave: the first divergence moved from tick 551 to tick 576 (A raid: …):
progress, raise the tick in scenarios/divergences/mob_raid_first_wave.toml if intended:
  tick 576 entities unexpected: [EntityObs { kind: "minecraft:pillager", …
```

### 5.1 무엇이 달라졌나

- 선언된 디버전스(`scenarios/divergences/mob_raid_first_wave.toml`)는 `tick = 551` 이었다.
- 실제 첫 다이버전스는 **tick 576** 에서 시작한다.
- 다이버전스의 **모양은 그대로**다: `PathfindToRaidGoal` 을 든 `minecraft:pillager` 가 관측
  영역에 들어온다. 바닐라의 약탈자는 약 tick 600 부터 들어온다.
- 하네스가 이동을 **progress** 로 판정했다. 즉 우리 약탈자가 25틱 늦게 들어오게 되어 바닐라에
  **가까워졌다.**

### 5.2 원인이 엔진 쪽인가

시나리오 파일과 디버전스 선언 파일의 이력을 확인했다.

```
scenario file:      27107d57 Rename paths vanillite -> soulshale (#480)
divergence toml:    42fe724b Rename the project Vanillite -> Soulshale … (#480)
                    27107d57 Rename paths vanillite -> soulshale (#480)
```

둘 다 이름 변경 이후 **바뀐 적이 없다.** 따라서 틱 이동은 시나리오나 선언 때문이 아니다.

우리 엔진 쪽에서 이 시나리오에 영향을 줄 수 있는 변경은 두 가지뿐이다.

1. **상류 `v0.1.0-beta.15+mc26.3` 머지**(`worklog/33`). 이 시나리오는 `spawn_mobs` 게임 규칙이
   `false` 이므로 자연 생성기가 아예 돌지 않는다. 따라서 `worklog/35` 의 `SpawnTable::any_cost`
   변경은 **이 시나리오에 영향을 줄 수 없다.**
2. `worklog/34`·`35` 의 계측은 전부 `#[cfg(test)]` 이다.

**결론**: 틱 이동은 엔진 변화에서 왔고, 가장 유력한 원인은 beta.15 머지다. 다만 **이전 Bulk 골든이
`target/goldens` 에 남아 있지 않아서**(git 추적 대상이 아니다) 특정 커밋으로 귀속시키지는 못했다.
이것은 미해결 질문으로 남긴다.

### 5.3 조치

하네스가 요청한 대로 선언 틱을 올렸다.

```toml
tick = 576
cause = "… a pillager of Soulshale's wave enters the observed region at tick 576, Vanilla's
raiders only from about tick 600 (raider path finding / PathfindToRaidGoal)"
owner = "gameplay-developer #283"
```

**이것은 테스트를 느슨하게 만든 것이 아니라 엄격하게 만든 것이다.** 선언 틱을 올리면 tick
551~575 가 이제 일치해야 한다. 실제로 일치하므로(하네스가 첫 다이버전스를 576 이라고 보고했다)
합법적이다. 새로 숨겨지는 다이버전스는 없다.

`cause` 의 "level random equal through tick 550" 문구는 **손대지 않았다.** 레벨 난수가 실제로
어디까지 일치하는지 다시 확인하지 않았기 때문이다. 하네스가 576 이전에는 어떤 다이버전스도
보고하지 않았으므로 575 까지는 일치한다고 추측할 수 있지만, 확인하지 않은 것을 확인한 것처럼
쓰지 않는다.

### 5.4 재실행

```
mob_raid_first_wave [serial] build 0.975 s, ticks 1.106 s
mob_raid_first_wave [parallel] build 0.644 s, ticks 1.096 s
scenario mob_raid_first_wave ok in 4.059 s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 4.14s
BULK_EXIT=0
```

**Bulk 티어가 이제 통과한다.**

## 6. 검증

| 항목 | 결과 |
|---|---|
| `cargo xtask golden check` | `goldens: all current`, EXIT 0 |
| `cargo xtask golden regen --bulk` | 1개 기록, `goldens: all current`, EXIT 0 |
| parity `bulk_scenarios` (`release-fast`, `--ignored`) | 1 passed / 0 failed, EXIT 0 |
| parity `fast_scenarios` (`release-fast`) | 697 시나리오 ok, EXIT 0 (`worklog/35` 시점) |

fast 티어는 `mob_raid_first_wave.toml` 과 무관한 파일이므로 다시 돌리지 않았다.

## 7. 남은 문제

- **Bulk 골든은 저장소에 없다.** `target/goldens/` 는 git 추적 대상이 아니므로, 깨끗한 체크아웃에서는
  `bulk_scenarios` 가 "골든 없음"으로 실패한다. 실행하려면 먼저
  `cargo xtask golden regen --bulk` 로 기록해야 한다.
- **`mob_raid_first_wave` 의 틱 이동(551 → 576)을 특정 커밋으로 귀속하지 못했다.** 이전 Bulk 골든이
  남지 않아서다. beta.15 머지가 유력하지만 확인하지 않았다.
- **약탈자 경로 탐색(`PathfindToRaidGoal`)의 차이는 그대로 남아 있다.** 다이버전스가 25틱 늦어진
  것은 개선이지 해결이 아니다. 선언된 소유자는 `gameplay-developer #283` 이다.
- `worklog/34` §2 의 A-2~A-5 는 측정 없이 목록으로만 남아 있다.
- 감사 B 의 B 항(연결 제한자 락 경합) 미측정, A·D 항은 결정만 하고 구현하지 않았다.
- `JumpCandidates` 박싱의 goat 롱점프 성능 영향 미측정.
- 머지 후 +2.45 % 의 원인 미귀속, parity 간헐 실패(17회 중 1회, 이후 18회 연속 통과) 미해결.

## 8. 변경 파일

- `crates/soulshale-test/scenarios/divergences/mob_raid_first_wave.toml` — `tick` 551 → 576,
  `cause` 안의 틱 번호도 같이.
- `worklog/36-bulk-tier-parity.md` — 이 문서.

엔진 코드 변경 없음.
