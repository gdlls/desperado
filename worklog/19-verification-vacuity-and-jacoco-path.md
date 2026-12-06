# 19. 검증 모드의 공허성과 JaCoCo 데이터 유실 — 검증 도구 자체의 결함 2건

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.11`, Minecraft 26.3, HEAD `7601fd01 Land release/beta.11`
목표 연결: §3(참조 서버 차등 시험·분기 커버리지), §6(병렬 실행의 정확성 검증), §9(경쟁 상태), §13(검증 없이 완료 보고 금지)

`worklog/18` 은 검증 도구를 **실행 가능**하게 만들었다. 이 문서는 그 도구를 실제로 돌리면서
발견한, 도구 **자체**의 결함 2건을 기록한다. 둘 다 "시험이 통과한다"는 말을 신뢰할 수
없게 만드는 종류의 결함이다.

---

## 1. 결함 1 — parity 의 "검증 모드"는 공허했다

### 1.1 무엇을 주장하고 있었나

`crates/soulshale-test/src/runner.rs` 의 모듈 주석:

> Scenario parity with Vanilla: every scenario runs serially and in parallel (verify mode)
> and its trace must equal the golden exactly.

`runner::check` 의 구현:

```rust
let serial = record(scenario, factory, Execution::Serial)?;
let parallel = record(scenario, factory, Execution::Parallel)?;
let diff = serial.diff(&parallel, DIFF_LIMIT);
if !diff.is_empty() {
    return Err("verify mode: the parallel run differs from the serial run: …");
}
```

`crates/soulshale-test/src/world.rs` 는 `Execution` 을 이렇게 문서화한다.

```rust
/// Compute pool jobs run inline in submission order (test mode, section 3.7).
Serial,
/// Compute pool jobs run on worker threads.
Parallel,
```

### 1.2 실제로는

`Execution` 을 받는 월드 팩토리는 **세 개뿐이고, 셋 다 인자를 버린다.**

| 팩토리 | 시그니처 | 실제 스케줄러 |
|---|---|---|
| `game_world::GameWorld::factory` | `(spec, _execution)` | `executor: Arc::new(InlineExecutor)` (`game_world.rs:793`) |
| `server_world::ServerWorld::factory` | `(spec, _execution)` | `Box::new(soulshale_server::InlineScheduler)` (`server_world.rs:255`) |
| `world::StandIn::factory` | `(spec, _execution)` | — |

`Execution` 은 `runner::record` → `stream` → `factory` 로 전달된 뒤 사라진다. 코드베이스
전체에서 `Execution` 을 실제로 **읽는** 곳은 없다.

따라서 `check` 는 **같은 결정적 계산을 두 번 돌려 서로 비교**한다. 두 트레이스는 항상
같으므로 `verify mode` 단언은 **절대 실패할 수 없다.** 그리고 그 대가로 parity 스위트의
실행시간은 두 배가 된다.

### 1.3 왜 중요한가

- §6 은 "정확성을 검증할 수 있는 기준 실행 경로를 확보한다"를 요구한다. 671개 시나리오
  parity 스위트는 그 역할을 한다고 문서화되어 있었지만, **병렬 실행 경로에 대해서는 아무것도
  검증하지 않았다.**
- 병렬 틱 단계의 직렬/병렬 동등성을 실제로 확인하는 시험은 `stream_identity` 뿐이다. 그것도
  `#[ignore]` 2개, 합성 시나리오 1개(120틱, 플레이어 16/64명)가 전부다.
- `worklog/11`·`worklog/17` 은 헬퍼 스레드를 켜도 상태 해시가 같다고 보고했다. 그 근거는
  `stream_identity` 와 `mob_bench`/`scale_bench` 의 해시 비교였지, parity 스위트가 아니었다.
  **parity 스위트가 그 근거를 제공한다고는 이제 말할 수 없다.**

### 1.4 수정

`ServerWorld::factory` 가 `Execution` 을 실제로 반영한다.

```rust
pub const PARITY_HELPERS: usize = 3;

fn scheduler_for(execution: Execution) -> Box<dyn soulshale_server::Scheduler> {
    match execution {
        Execution::Serial => Box::new(soulshale_server::InlineScheduler),
        Execution::Parallel => Box::new(crate::phase_threads::PhaseThreads::new(PARITY_HELPERS)),
    }
}
```

`PhaseThreads` 는 `spawn_background` 를 인라인으로 유지하므로 청크는 여전히 "요청한 틱 안에"
도착한다(`phase_threads.rs` 의 설계 의도). 바뀌는 것은 틱 단계의 urgent 작업 —
플레이어 충돌·블록 워크 선행 계산, 병렬 트래킹, 팬아웃, 몹 경로탐색 — 이 3개 헬퍼
스레드에서 돈다는 점이다.

그리고 `runner::check` 는 **두 실행이 실제로 다를 때만** 두 번째 기록을 한다.

```rust
fn verify_mode_applies(scenario: &Scenario) -> bool {
    scenario.world.dimensions
}
```

`server_world::factory` 가 `spec.dimensions` 로 디스패치하므로, 이 조건은 정확히 "병렬 틱
단계가 있는 월드인가"이다. 헤드리스 레벨에는 병렬 단계가 없으므로 두 번째 기록은 같은
계산의 반복일 뿐이다.

### 1.5 검증

| 항목 | 결과 |
|---|---|
| `server_world::tests::parallel_execution_runs_the_tick_phases_on_threads` | 통과 (`Serial` 0, `Parallel` 3) |
| `runner::tests::verify_mode_covers_the_scenarios_across_dimensions` | 통과 (119/671 이 `dimensions`) |
| 변이: `scheduler_for` 가 항상 `InlineScheduler` 반환 | 시험 FAILED (`left: 0, right: 3`) |
| dimensions 시나리오 4개 부분 실행 (`command_item_component_errors`, `command_snbt_errors`, `command_feedback_errors`, `block_wet_sponge_nether`) | 4/4 통과, 128.8 s |

**시나리오 분포** (실측): `dimensions: true` 119건(총 5 647틱), 헤드리스 552건(총 66 494틱).
이전에는 671건 전부에서 두 번째 기록이 공허했다. 이제 119건에서 실제 병렬 검증이 일어난다.

### 1.6 남은 것

- `PARITY_HELPERS = 3` 은 타협값이다. 8개 시나리오 워커가 동시에 돌 때 시나리오당
  4스레드(틱 스레드 + 3) = 최대 32스레드가 8코어에 걸린다. 과구독은 인터리빙 다양성을
  늘려 경쟁 조건 발견에는 유리하지만, 그 자체로 정당화한 값은 아니다.
- `GameWorld` 에는 병렬 단계가 **없다.** 헤드리스 레벨의 틱은 전부 호출 스레드에서 돈다.
  552개 시나리오는 병렬 검증을 받지 않는다. 이건 결함이 아니라 구조적 한계이며, 숨기지
  않는다.

---

## 2. 결함 2 — JaCoCo 가 비ASCII 경로에서 조용히 아무것도 쓰지 않는다

### 2.1 증상

`cargo xtask parity coverage --jobs 2 --heap 4g` (671 시나리오, 84개 기록 JVM):

```
coverage: recorded in 2533 s, 0 failed
error: no coverage data in C:\Users\ghdrl\Documents\코딩\Desperado\soulshale\target/parity-coverage\exec
```

**671개 시나리오가 바닐라에서 0 실패로 기록됐는데 커버리지 데이터는 0바이트였다.**
`exec` 디렉터리는 비어 있고, 84개 로그 어디에도 JaCoCo 관련 줄이 없다.

### 2.2 분리 실험

같은 에이전트 jar, 같은 옵션, `destfile` 만 바꾼 세 번의 실행(`java -version`):

| `destfile` 경로 | 결과 |
|---|---|
| `C:\soulshale-target\jacoco-probe\probe.exec` (ASCII), `includes=net.minecraft.*` | **42 바이트 생성** |
| 같은 ASCII 경로, `includes` 없음 | **42 바이트 생성** |
| `C:\Users\ghdrl\Documents\코딩\...\exec\probe3.exec` (비ASCII) | **생성 안 됨** |

에이전트 jar 자체는 비ASCII 경로(`...\target\vanilla\jacoco\...`)에 있어도 정상 동작했다.
**`destfile` 경로만** 문제였다.

같은 디렉터리 트리에 대한 다른 기록은 성공했다는 점이 대조적이다. 레코더의
`Files.writeString(out, trace, UTF_8)` 는 비ASCII 경로의 `traces\0.json` … `traces\670.json`
671개를 정상적으로 썼다. 즉 JVM 의 경로 처리가 전반적으로 깨진 것이 아니라, JaCoCo
에이전트의 `destfile` 쓰기만 조용히 실패한다.

### 2.3 수정

```rust
fn exec_dir(out: &Path) -> PathBuf {
    if out.as_os_str().is_ascii() {
        out.join("exec")
    } else {
        std::env::temp_dir().join("soulshale-parity-coverage-exec")
    }
}
```

`run_coverage`·`record_all`·퍼즈 append 경로가 모두 이 디렉터리를 쓴다. 출력 디렉터리
(`traces`, `logs`, `html`, `coverage.json`, `summary.md`)는 그대로 둔다.

### 2.4 검증

| 항목 | 결과 |
|---|---|
| `coverage::tests::the_coverage_data_lands_on_an_ascii_path` | 통과 (비ASCII 입력 → ASCII 경로, 출력 디렉터리 밖) |
| 소수 시나리오 종단 실행 (2개) | `[INFO] Loading execution data file C:\Users\ghdrl\AppData\Local\Temp\soulshale-parity-coverage-exec\run-0000.exec` → `[INFO] Analyzing 6857 classes.` → `coverage: 27.4% of Vanilla's gameplay code exercised (instructions)` |

수정 없이는 같은 명령이 42분 뒤 `no coverage data` 로 끝났다.

### 2.5 의미

`cargo xtask parity coverage` 는 §3 의 "참조 서버의 분기 및 실행 경로 커버리지 분석"을
구현하는 유일한 도구다. 이 도구는 **비ASCII 체크아웃 경로에서 42분 동안 671개 시나리오를
기록하고도 아무 결과도 내지 않는다.** 그리고 실패는 실행 끝에야 드러난다. CI 가 ASCII
경로에서만 돌면 영영 발견되지 않는다.

`parity fuzz` 는 `coverage.json` 을 읽어 커버리지가 낮은 쪽으로 시나리오 가중치를
둔다. 데이터가 없으면 그 가중치도 없다.

---

## 3. 이 문서의 수치 출처

| 수치 | 출처 |
|---|---|
| `dimensions: true` 119건 / 헤드리스 552건, 틱 합 5 647 / 66 494 | `crates/soulshale-test/scenarios/*.json` 671개 파싱 |
| 데이터팩 시나리오 28건 (직렬 `alone` 실행) | 같은 파일, `datapack` 키 |
| 커버리지 기록 2 533 s, 84 JVM, 0 실패 | `cargo xtask parity coverage --jobs 2` |
| JaCoCo 분리 실험 3건 | `java -javaagent:… -version` |
| 6857 클래스 분석, 2개 시나리오로 27.4 % | 소수 시나리오 종단 실행 |

전체 671개 시나리오의 커버리지 수치는 §4 에 이어서 기록한다.

---

## 4. 바닐라 분기 커버리지 실측 — 671개 시나리오

### 4.1 실행 조건

```
$env:SOULSHALE_PROFILE='vanilla'
cargo xtask parity coverage --jobs 4 --heap 4g
```

| 항목 | 값 |
|---|---|
| 시나리오 | 671개 전부 |
| 기록 JVM | 84개 |
| 실패 | **0** |
| 기록 시간 | 2 296 s |
| 로드된 `.exec` | 84개 |
| 분석 클래스 | 6 857개 |
| 산출물 | `target/parity-coverage/{summary.md,coverage.json,jacoco.xml,html/}` |

`coverage.json` 의 `excluded_instructions = 59 172` 는 `coverage.rs::exclude` 가 뺀 것이다:
크리에이티브 탭(클라이언트), `NOT_IN_GAME` 목록, 데이터 생성용 `bootstrap(BootstrapContext)`,
`toString`, 크래시 리포트 세부. 서버가 게임 중에 돌지 않는 코드다.

### 4.2 결과 요약

| 범위 | 명령어 | 분기 | 메서드 |
|---|---:|---:|---:|
| **게임플레이** (`net.minecraft` 중 worldgen/storage/network/infrastructure 제외) | **71.5 %** | **52.8 %** | **70.8 %** |
| 전체 `net.minecraft` | 51.8 % | 44.3 % | 58.1 % |

게임플레이 범위의 절대값: 명령어 480 486 / 671 669, 분기 31 037 / 58 728, 메서드 26 320 / 37 187.

**분기 52.8 %가 명령어 71.5 %보다 낮다는 점이 핵심이다.** 실행된 명령어 안에서도
거의 절반의 분기가 한쪽으로만 지나간다. 즉 "코드가 돈다"는 것과 "양쪽 경로가 검증됐다"는
것은 다르다.

### 4.3 영역별

| 영역 | 명령어 % | 분기 % | 메서드 % | 클래스 | touched | 놓친 명령어 |
|---|---:|---:|---:|---:|---:|---:|
| entity AI | 72.4 | 57.3 | 75.1 | 332 | 326 | 13 571 |
| mobs | 64.9 | **40.9** | 69.2 | 460 | 447 | 36 016 |
| player | 58.9 | 45.3 | 61.4 | 66 | **43** | 10 920 |
| entities | 77.1 | 62.0 | 75.7 | 166 | 138 | 11 758 |
| combat | 82.4 | 58.2 | 82.7 | 11 | 11 | 319 |
| projectiles | 68.5 | 49.4 | 77.7 | 34 | 32 | 3 777 |
| vehicles | 70.3 | 55.1 | 70.3 | 28 | 25 | 2 838 |
| effects, enchantments & potions | 80.4 | 59.0 | 78.3 | 89 | 86 | 2 241 |
| items | 76.6 | **45.1** | 76.8 | 230 | 215 | 9 229 |
| inventory & crafting | 74.8 | 53.9 | 64.5 | 204 | 191 | 5 951 |
| villager trading | 81.6 | 80.6 | 68.8 | 8 | 8 | 271 |
| blocks | 75.5 | 50.2 | 77.4 | 378 | 363 | 19 026 |
| block entities | 69.4 | 53.4 | 67.4 | 112 | 105 | 7 414 |
| redstone | 71.1 | 56.6 | 73.8 | 85 | 80 | 6 190 |
| fluids | 86.5 | **82.4** | 84.8 | 21 | 20 | 517 |
| world & level | 74.6 | 59.8 | 73.5 | 328 | 288 | 11 616 |
| chunks, lighting & level loading | 72.0 | 66.6 | 75.4 | 125 | 106 | 9 600 |
| commands | 72.6 | 56.9 | 68.1 | 344 | 322 | 15 997 |
| advancements & statistics | 65.9 | 56.4 | 61.2 | 207 | 181 | 5 814 |
| loot | 71.4 | 59.4 | 57.2 | 269 | 228 | 4 876 |
| scoreboard, teams & boss bars | 87.4 | 76.2 | 86.8 | 33 | 30 | 527 |
| data packs & registries | 67.4 | **45.5** | 63.3 | 372 | 287 | 12 715 |
| *world generation* (비게임플레이) | 28.2 | 19.2 | 38.8 | 788 | 531 | 101 030 |
| *storage & data fixing* (비게임플레이) | 26.1 | 18.9 | 42.0 | 608 | 541 | 123 797 |
| *network* (비게임플레이) | 43.6 | 27.6 | 40.9 | 609 | 472 | 24 120 |
| *infrastructure* (비게임플레이) | 21.5 | 20.0 | 25.3 | 913 | 421 | 137 614 |

하위 5개(분기): mobs 40.9, items 45.1, data packs & registries 45.5, player 45.3,
projectiles 49.4. 상위 3개: fluids 82.4, villager trading 80.6, scoreboard/teams/boss bars 76.2.

`player` 영역은 클래스 66개 중 **43개만 한 번이라도 실행됐다.** 23개 클래스가 완전히
미검증이다.

### 4.4 가장 큰 미커버 게임플레이 클래스 30개

`coverage.json` 의 `gaps` (놓친 명령어 순). `uncovered` 는 한 번도 실행되지 않은 메서드.

| 클래스 | 영역 | 놓친 명령어 | 실행률 | 미커버 메서드(일부) |
|---|---|---:|---:|---|
| `ServerGamePacketListenerImpl` | player | 3 340 | 48.2 % | handleSetCommandBlock, handleTestInstanceBlockAction, handlePlaceRecipe, handleInteract, handleSetCreativeModeSlot, collectSignedArguments, handleChatSessionUpdate, handleSetCommandMinecart |
| `LivingEntity` | entities | 2 107 | 79.6 % | handleEntityEvent, updateFallFlyingMovement, travelInLava, recreateFromPacket, updateFallFlying, makeDrownParticles, handleDamageEvent |
| `Entity` | entities | 1 666 | 83.5 % | turn, getInterpolatedBoundingBox, lerpPositionAndRotationStep, pick, recreateFromPacket, getEyePosition, belowNameDisplay |
| `ServerPlayer` | player | 1 615 | 70.6 % | readAdditionalSaveData, loadAndSpawnParentVehicle, loadAndSpawnEnderPearl, setEntityOnShoulder, openNautilusInventory, drop |
| `UpgradeData` | chunks | 1 414 | **9.4 %** | BlockFixers.\<clinit\>, BlockFixers$4.processChunk, write, BlockFixers$3.updateShape |
| `Player` | player | 1 215 | 72.2 % | getRopeHoldPosition, readAdditionalSaveData, die, printPlayerPermissions, tryToStartFallFlying |
| `Fox` | mobs | 1 207 | 68.6 % | FoxEatBerriesGoal.pickSweetBerries, spitOutItem, pickUpItem, SleepGoal.start, FoxSearchForItemsGoal.tick |
| `TestInstanceBlockEntity` | block entities | 1 188 | **8.6 %** | runTest, export, saveTest, processStructureBoundary |
| `OldUsersConverter` | player | 1 136 | **0 %** | convertIpBanlist, convertPlayers, convertUserBanlist, convertOpsList, convertWhiteList |
| `NaturalSpawner` | world & level | 1 092 | **17.1 %** | spawnMobsForChunkGeneration, spawnCategoryForPosition, isValidSpawnPostitionForType, SpawnState.afterSpawn, isRightDistanceToPlayerAndSpawnPoint, getTopNonCollidingPos, SpawnState.canSpawn |
| `ChunkGenerator` | chunks | 1 088 | 29.4 % | createStructures, getNearestGeneratedStructure, getStructureGeneratingAt, getMobsAt, tryGenerateStructure |
| `ServerLevel` | chunks | 1 036 | 75.9 % | saveDebugReport, dumpEntities, dumpBlockEntityTickers, fillReportDetails |
| `FishingHook` | projectiles | 993 | 40.0 % | catchingFish, calculateOpenWater, getOpenWaterTypeForBlock, getOpenWaterTypeForArea |
| `ItemStack` | items | 946 | 63.0 % | addDetailsToTooltip, matchesIgnoringComponents, getTooltipLines, addAttributeTooltips |
| `Cat` | mobs | 912 | 43.5 % | mobInteract, CatRelaxOnOwnerGoal.\*, getBreedOffspring, CatTemptGoal.tick |
| `Turtle` | mobs | 896 | 42.9 % | TurtleLayEggGoal.tick, TurtleTravelGoal.\*, TurtleGoHomeGoal.\*, TurtleBreedGoal.breed, travelInWater |
| `Bee` | mobs | 871 | 71.1 % | BeeGrowCropGoal.tick, pathfindRandomlyTowards, mobInteract, BeeGoToKnownFlowerGoal.tick, BeeGoToHiveGoal.\* |
| `SpreadPlayersCommand` | commands | 853 | **7.5 %** | spreadPositions, setPlayerPositions, spreadPlayers, Position.getSpawnY, Position.isSafe |
| `ChunkMap` | chunks | 852 | 76.2 % | dumpChunks, handleChunkLoadFailure, getChunkDebugData, forEachEntityTrackedBy |
| `Dolphin` | mobs | 843 | 42.6 % | ItemGoal.drop, DolphinSwimWithPlayerGoal.\*, MoveToItemGoal.\*, pickUpItem |
| `BlockStateParser` | commands | 838 | 37.9 % | readVagueProperties, suggestVaguePropertyValue, suggestOpenVaguePropertiesOrNbt, serialize, hasBlockEntity |
| `PiglinAi` | mobs | 835 | 53.0 % | stopHoldingOffHandItem, pickUpItem, hoglinsOutnumberPiglins, throwItemsTowardPos, getBarterResponseItems |
| `EnderDragon` | mobs | 788 | 72.0 % | tickDeath, onCrystalDestroyed, knockback, handleKillingBlow, canAttack |
| `Panda` | mobs | 781 | 70.7 % | handleRoll, setGeneFromParents, getBreedOffspring, PandaPanicGoal, PandaLieOnBackGoal |
| `Camel` | mobs | 776 | 45.4 % | handleEating, executeRidersJump, sitDown, standUp, canMate |
| `Villager` | mobs | 758 | 62.3 % | shouldRestock, eatUntilFull, gossip, catchUpDemand, restock, tellWitnessesThatIWasMurdered |
| `Mob` | entities | 733 | 77.0 % | getEquipmentForSlot, compareArmor, canReplaceEqualItem, compareWeapons, getApproximateAttributeWith |
| `LinkFSPath` | data packs | 698 | **0 %** | endsWith, resolveName, startsWith, relativize, equals, subpath |
| `Wolf` | mobs | 694 | 60.0 % | mobInteract, getBreedOffspring, canMate, getTexture, tryToTame, getTailAngle |
| `Raider` | mobs | 686 | 47.1 % | pickUpItem, HoldGroundAttackGoal.\*, RaiderCelebration.tick, isCaptain, ObtainRaidLeaderBannerGoal |

### 4.5 이 숫자가 실제로 말하는 것

**미검증 영역(확인된 것):**

1. **자연 스폰** — `NaturalSpawner` 17.1 %. 청크 생성 시 스폰(`spawnMobsForChunkGeneration`),
   스폰 카테고리별 한도(`SpawnState.canSpawn`/`afterSpawn`), 플레이어·스폰 포인트 거리 조건
   (`isRightDistanceToPlayerAndSpawnPoint`), 지표 위치 탐색(`getTopNonCollidingPos`)이
   모두 미실행. 671개 시나리오에 자연 스폰을 관찰하는 시나리오가 사실상 없다.
2. **플레이어 패킷 처리** — `ServerGamePacketListenerImpl` 48.2 %. 명령블록 설치, 테스트
   인스턴스 블록, 레시피 배치, 상호작용, 크리에이티브 슬롯, 채팅 세션, 명령 마인카트가
   미검증. `player` 영역 클래스 23개는 한 번도 실행되지 않았다.
3. **저장·재접속** — `ServerPlayer::readAdditionalSaveData`, `loadAndSpawnParentVehicle`,
   `loadAndSpawnEnderPearl`, `setEntityOnShoulder` 가 미실행. §3 의 "저장·재로드·재접속
   비교"는 이 스위트에서 **근거가 없다.**
4. **구 월드 업그레이드** — `UpgradeData` 9.4 % (`BlockFixers`).
5. **구조물 배치** — `ChunkGenerator` 29.4 %. `createStructures`, `tryGenerateStructure`,
   `getNearestGeneratedStructure`.
6. **낙하 비행·용암 이동·익사** — `LivingEntity::updateFallFlyingMovement`, `travelInLava`,
   `makeDrownParticles`.
7. **낚시** — `FishingHook` 40 %. `catchingFish`, `calculateOpenWater`.
8. **동물 AI** — Fox 68.6, Cat 43.5, Turtle 42.9, Bee 71.1, Dolphin 42.6, Panda 70.7,
   Camel 45.4, Wolf 60, Raider 47.1, PiglinAi 53.0. 번식(`getBreedOffspring`, `canMate`),
   아이템 줍기(`pickUpItem`), 상호작용(`mobInteract`), 물속 이동(`travelInWater`)이
   반복적으로 빠진다.
9. **엔더드래곤** — `EnderDragon` 72 %, `world.entity.boss.enderdragon.phases` 패키지 18.6 %.
10. **주민 재입고·가십** — `Villager::shouldRestock`, `restock`, `gossip`, `catchUpDemand`.
11. **명령어** — `SpreadPlayersCommand` 7.5 %, `BlockStateParser` 37.9 %(모호 속성 파싱·추천).
12. **데이터팩 경로 처리** — `LinkFSPath` 0 %.
13. **레거시 플레이어 데이터** — `OldUsersConverter` 0 %.

**시나리오 이름 집계와의 대조** (671개 파싱): mob 249, block 148, item 73, command 28,
dimension 23, player 21, fluid 19, fuzz 18, entity 14, light 8, minecart 8, progress 7,
datapack 6, inventory 5, lightning 5, trade 3, redstone 3, rule 3.
이름에 lever/button/pressure/biome/brewing/sensor 가 들어간 시나리오는 **0건**이다.
즉 레버·버튼·압력판·양조대·센서(sculk) 계열은 전용 시나리오가 없고, 다른 시나리오의
부수 효과로만 건드려진다.

### 4.6 이 측정의 한계

- **바닐라 JVM 의 커버리지이지 Soulshale 코드의 커버리지가 아니다.** 바닐라가 실행하지
  않은 코드를 Soulshale 이 구현했는지 여부는 이 수치로 알 수 없다. "검증이 없다"는
  사실만 확정된다.
- 84개 JVM 으로 나눠 기록했으므로 JVM 간 중복 실행이 포함된다.
- `network`(43.6 %)·`infrastructure`(21.5 %)는 게임플레이 집계에서 뺐다. 네트워크 프로토콜
  (§3 "네트워크 프로토콜, 클라이언트 동기화") 검증은 이 수치와 별개로 다뤄야 한다.
- `world generation` 28.2 %는 `worldgen sweep` / `light sweep` 가 별도로 담당한다.
- 커버리지가 낮다고 해서 반드시 결함 위험이 높은 것은 아니다. 다만 "검증 없이 완료 보고
  금지"(§13) 원칙상 이 목록은 숨기지 않고 남긴다.

### 4.7 다음 단계

`parity fuzz` 는 `coverage.json` 을 읽어 커버리지가 낮은 쪽으로 시나리오 가중치를 둔다.
이제 실제 데이터가 있으므로 그 가중치가 의미를 갖는다. 우선순위는 §4.5 의 1~6번이다.
