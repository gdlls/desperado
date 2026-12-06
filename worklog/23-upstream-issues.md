# 23. 상류 이슈 5건 처리 — #14·#12 수정, #6·#8 재현 불가, #13 조사

날짜: 2026-12-06
대상: Soulshale `0.1.0-beta.14` (+ Desperado 브랜딩, worklog 22), Minecraft 26.3
목표 연결: §2(전수 감사), §3(참조 서버 차등 시험), §5(외부 기술·1차 출처), §13(검증 없이 완료 보고 금지)

---

## 0. 바닐라 1차 출처 확보

추측으로 결론 내리지 않기 위해 Mojang 의 `server.jar` 를 받아 검증하고, 바이트코드를 직접 읽었다.
26.3 jar 는 **난독화되어 있지 않아** `javap -p -c` 로 게임 로직을 그대로 확인할 수 있다.

| 항목 | 값 |
|---|---|
| 다운로드 | `https://piston-data.mojang.com/v1/objects/33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c/server.jar` |
| SHA-1 (62 294 556 B) | `33680f5f2ac32864d6d7cf5e56a705fdb3e05f4c` — `data/vanilla/version.toml` 과 일치 |
| 내부 jar | `META-INF/versions/26.3/server-26.3.jar` (26 652 008 B) |
| SHA-256 | `a362163eec5d1612d520772bc16e5b39c09e3b234fdc045f56bf544284ee8ae6` — 일치 |
| 위치 | `soulshale/target/vanilla/26.3/` (`xtask/src/golden.rs::vanilla_work` 가 기대하는 경로) |

이 jar 로 확인한 것: `EndCrystal.tick`, `BaseFireBlock.getState`, `FireBlock.getStateForPlacement`,
`AbstractGolem.removeWhenFarAway`, `Mob.checkDespawn`, `Enderman.requiresCustomPersistence`,
`AbstractBoat.getDismountLocationForPassenger`, `NaturalSpawner` 전체, `ChunkGenerator.getMobsAt`,
`EnvironmentAttributes`, `ServerExplosion.explode`, `EnderDragonFight.tick`/`updateCrystalCount`/
`tryRespawn`/`respawnDragon`/`resetSpikeCrystals`/`setDragonKilled`, `DragonRespawnStage$1`~`$4`,
`EndCrystalItem.useOn`, 그리고 `the_end` / `end_highlands` / `plains` 바이옴과
`the_end` / `overworld` `dimension_type` JSON, `minecraft:tags/damage_type/is_explosion.json`.

jar 전체에서 심볼을 찾을 때 쓴 방법(같은 절차로 `tryRespawn` 의 호출자가 `EndCrystalItem` 과
`EnderDragonFight` 뿐이고, `resetSpikeCrystals` 의 호출자가 `DragonRespawnStage$4` 와
`EnderDragonFight` 뿐임을 확인했다):

```powershell
$needle=[System.Text.Encoding]::ASCII.GetBytes('tryRespawn')
$zip=[System.IO.Compression.ZipFile]::OpenRead($inner)
foreach ($e in $zip.Entries) {
  if (-not $e.FullName.EndsWith('.class')) { continue }
  $s=$e.Open(); $ms=New-Object System.IO.MemoryStream; $s.CopyTo($ms)
  if ([System.Text.Encoding]::ASCII.GetString($ms.ToArray()).Contains($needle)) { $e.FullName }
  $ms.Dispose(); $s.Dispose()
}
$zip.Dispose()
```

---

## 1. 이슈 #14 — 엔드 크리스탈의 불 방향 (수정)

**증상**(원문): 피스톤으로 크리스탈을 플랭크 벽 쪽으로 밀면 불이 벽을 향해야 하는데 바닥을 향해 떠 있다.

**바닐라**: `EndCrystal.tick()` 은 `getDragonFight() != null` 이고 자기 블록이 공기이면
`BaseFireBlock.getState(level, pos)` 로 불을 놓는다. `BaseFireBlock.getState` 는 아래 블록이
`SOUL_FIRE_BASE_BLOCKS` 면 소울 파이어, 아니면 `FireBlock.getStateForPlacement` 이고,
그 결과는 아래가 가연성이거나 윗면이 튼튼하면 기본 상태, 아니면 5방향(N/S/E/W/UP)에
`canBurn(이웃)` 을 넣은 상태다.

**원인**: `crates/soulshale-game/src/mob/boss/dragon/crystal.rs::tick_crystal` 이
`ids::FIRE.default_state()` 로 불을 놓아 이웃을 전혀 보지 않았다.

**수정**: `crate::block::place::base_fire_state(t.level, pos)` 로 교체. 미사용이 된
`use soulshale_data::block::ids;` 제거, doc 주석의 "below it" → "in its own block" 정정.

**검증**
- 재현 시험 `mob::boss::dragon::sim_tests::the_crystal_fire_takes_its_faces_from_its_neighbours`:
  크리스탈 동쪽에 플랭크, 아래 공기 → `east=true`, 나머지 false, `age=0`.
- **변이 시험**: 구현을 `ids::FIRE.default_state()` 로 되돌리면 `east: false` 로 FAILED. 복원 후 통과.
- 커밋 `374175d3`.

---

## 2. 이슈 #12 — 엔드 시티 셜커 소멸 (수정)

**증상**: 구조물에서 생성된 엔티티(특히 셜커)가 일반 몹처럼 소멸한다. 128 블록 넘는 렌더 거리에서
생성 즉시 제거된다.

**바닐라**: `AbstractGolem.removeWhenFarAway(double)` 은 `iconst_0; ireturn` — **항상 false** 다.
`Shulker` 는 이를 재정의하지 않는다. `Mob.checkDespawn()` 은 두 소멸 분기 모두에서
`removeWhenFarAway(d)` 를 요구하고 `isPersistenceRequired() || requiresCustomPersistence()` 이면 건너뛴다.
jar 전체를 스캔해 `setPersistenceRequired` 를 호출하는 구조물 클래스를 찾으면
`OceanRuinPieces$OceanRuinPiece`, `SwampHutPiece`, `WoodlandMansionPieces$WoodlandMansionPiece` 뿐이고
`EndCityPieces` / `StructureTemplate` / `StructurePiece` 에는 없다.
즉 엔드 시티 셜커는 영속 플래그가 아니라 `AbstractGolem` 으로 보호된다.

**수정**: `crates/soulshale-game/src/mob/fam/illager/mod.rs` 의 `impl FamilyHooks for Hooks` 에
`fn remove_when_far_away(kind: Kind) -> bool { kind != Kind::Shulker && Self::is_monster(kind) }` 추가.
`remove_when_far_away_mob` 은 패트롤/레이드 규칙 뒤에 이 함수를 부르므로 함께 고쳐진다.

**검증**
- 재현 시험 `mob::fam::illager::tests::shulkers_never_despawn_by_distance`: 셜커는
  `remove_when_far_away` 와 `remove_when_far_away_mob` 모두 `false`, 가문의 나머지 몬스터 9종
  (Witch/Pillager/Vindicator/Evoker/Illusioner/Vex/Ravager/Ghast/Blaze)은 `true`.
- **변이 시험**: 본문을 `Self::is_monster(kind)` 로 되돌리면
  `assertion failed: !Hooks::remove_when_far_away(Kind::Shulker)` 로 FAILED. 복원 후
  `cargo test -p soulshale-game --lib illager` → 13 passed / 0 failed.
- 커밋 `9b38dbe1`.

---

## 3. 이슈 #6 — 보트 하차 (재현 불가)

**증상**(원문, 버전 `3ba3d6c`): 물가에서 보트 하차 시 바닐라는 플레이어가 보는 방향의 블록으로
이동하는데 Soulshale 은 보트 안에 그대로 둔다.

**바닐라 26.3 확인** (`...vehicle.boat.AbstractBoat.getDismountLocationForPassenger`):
`getCollisionHorizontalEscapeVector(bbWidth*SQRT_OF_TWO, passengerWidth, yRot)` →
`BlockPos.containing(x, aabb.maxY, z)` → `below` → `!level.isWaterAt(below)` 이면
`getBlockFloorHeight` 2개 후보 → `getDismountPoses()` 순회 + `DismountHelper.canDismountTo` →
성공 시 `livingEntity.setPose(pose)` 후 반환, 실패 시 `super`.

저장소 `crates/soulshale-game/src/riding/dismount.rs` 의 보트 경로가 단계별로 일치함을 확인했다.
`LevelReader.isWaterAt` ≡ `crate::mob::is_water`, `BlockGetter.getBlockFloorHeight` ≡
`block_floor_height`, `DismountHelper.isBlockFloorValid` ≡ `floor_valid`, `canDismountTo` 박스 ≡
`can_dismount_to`.

**parity 검증**: `entity_694_dismount_boat_shore`, `entity_694_dismount_client_view` 두 시나리오를
`release-fast` 로 빌드해 실행 → **둘 다 ok** (1.077 s / 1.764 s, EXIT=0).
현재 코드(beta.14 + 우리 작업)는 바닐라 골든과 일치하므로 **#6 은 재현되지 않는다.**

**남은 구조적 차이 1건 (미수정)**: 바닐라는 하차 위치를 찾으면 `livingEntity.setPose(pose)` 를
호출하지만 저장소 `dismount_poses` 는 `(width, height)` 만 돌려주고 포즈를 적용하지 않는다
(`dismount_location` 이 `&Entities` 를 받기 때문). 이걸 고치면 이미 통과하는 694 골든을
깨뜨릴 위험이 있어 별도 과제로 남긴다.

---

## 4. 이슈 #8 — 엔드 엔더맨 스폰율 (재현 불가, 원인은 이미 고쳐짐)

**증상**(원문, 버전 `0.1.0-beta.11`): 엔드 메인 아일랜드에 엔더맨이 거의 없다. 플랫폼 근처에는
일부 생성, 엔드 분수 근처는 거의 0.

**상류 댓글 확인**: 같은 제보자가 beta.13(`fb6de0a`)에서 **고쳐진 것 같다**고 보고했다.
이슈가 열려 있는 이유는 남은 의심 — "바닐라는 3~4명 무리로 나오는데 Soulshale 은 3, 2, 1명 무리가
더 자주 나오는 것 같다" — 때문이다. 우리는 beta.14 에 있으므로 원래 증상은 재현 대상이 아니다.

**코드 대조 (전부 일치)**

| 지점 | 바닐라 | 저장소 |
|---|---|---|
| 스폰 목록 | `the_end` / `end_highlands` 의 `attributes` → `gameplay/natural_mob_spawns` → `argument` → `spawns_by_category.monster` = `[{type: enderman, count: 4, weight: 10}]`. attribute 기본값은 `MobSpawnSettings.EMPTY` | `spawn_table.rs` 가 같은 경로로 파싱, `spawn_entry` 가 `type`/`weight`/`count`(상수·`constant`·`uniform`) 처리 |
| 스폰 목록 선택 | `ChunkGenerator.getMobsAt` → 구조물 오버라이드 → `EnvironmentAttributeSystem.getValue(NATURAL_MOB_SPAWNS, pos)` | `natural.rs::mobs_at` → 요새/구조물 오버라이드 → `table.biome(...)` |
| 스폰 규칙 | `Monster.isDarkEnoughToSpawn`: sky > `nextInt(32)` 이면 거부 → `monsterSpawnBlockLightLimit` → `maxLocalRawBrightness <= monsterSpawnLightTest.sample()` | `rules.rs::is_dark_enough_to_spawn` 동일 |
| 엔드 `dimension_type` | `ambient_light 0.25`, `monster_spawn_block_light_limit 0`, `monster_spawn_light_level 15`(상수), `has_skylight true` | `dimensions.rs` 의 `the_end` = `ambient_light 0.25`, `monster_light_test (15,15)`, `has_sky_light true` |
| 엔드 하늘빛 | `gameplay/sky_light_level` 은 엔드에 없어 기본 15.0. `visual/sky_light_factor 0.0` 은 `spatiallyInterpolated`+`syncable` 인 클라이언트 시각 속성 | `sky_light_level: 15.0` |
| 스폰 거리 | `isRightDistanceToPlayerAndSpawnPoint`: `distance <= 576.0` 이면 거부, 리스폰 차원이 현재 차원과 같고 스폰 지점 `closerToCenterThan(pos, 24.0)` 이면 거부 | `distance.rs::right_distance` 동일 (오프셋 63 `double 24.0d` 확인) |
| 무리 크기 | `int max = Mth.ceil(random.nextFloat() * 4.0F)`, 목록 선택 후 `max = spawnerData.count().sample(random)` | `max = ceil(next_float()*4)`, `max = entry.sample_count(random)` |
| 무리 종료 | `totalSpawned >= getMaxSpawnClusterSize()` → return, `isMaxGroupSizeReached(groupSpawned)` → break | `cluster >= max_spawn_cluster_size(kind)` → return, `group_reached` → break |
| 소멸 | `Mob.checkDespawn`: peaceful, `persistent`, `d > despawn²`, `noActionTime > 600 && nextInt(800) == 0 && d > noDespawn²`, `d < noDespawn²` → `noActionTime = 0` | `living.rs::check_despawn` 동일 |
| 엔더맨 영속 | `Enderman.requiresCustomPersistence()` = `Monster.… || getCarriedBlock() != null`. `Monster` 에는 재정의가 없다 | `fam::requires_custom_persistence` 가 `Kind::Enderman` 이면 `carried.is_some()` |

**재현 시험 추가**: `mob::spawn::tests::the_end_spawns_ender_men` — `the_end` 스폰 테이블(엔더맨만,
4명 무리)과 엔드 `dimension_type` 환경(`has_fixed_time`, `ambient_light 0.25`,
`monster_block_light_limit 0`, `monster_light_test (15,15)`)에서 60틱 스폰.
결과 **엔더맨 71마리** (같은 시험의 오버월드 평지 = 좀비·거미·소·양 82마리와 대등).
엔드 스폰이 정상 동작함을 증명하는 회귀 시험으로 남긴다.

**결론**: 원래 증상은 beta.13 에서 고쳐졌고, 남은 무리 크기 의심도 코드상 차이가 없다.
제보자의 관찰이 실제 분포 차이인지 확인하려면 같은 시드로 바닐라 서버와 Soulshale 를 돌려
무리 크기 분포를 측정해야 한다. **이 측정은 수행하지 않았다.**

---

## 5. 이슈 #13 — 드래건 리스폰 시 크리스탈 기둥 폭발 (재현 불가)

**증상**(원문, 버전 `0.1.0-beta.13`): 드래건 리스폰 시 크리스탈이 남아 있는 기둥에서 폭발이 일어나
재생성된 흑요석과 크리스탈이 앉은 베드락까지 부서진다. 크리스탈을 부순 기둥은 정상.

**바닐라 확인**
- `EnderDragonFight.resetSpikeCrystals()`: 스파이크마다 `getTopBoundingBox()` 안의 `EndCrystal` 에
  `setPermanentlyInvulnerable(false)` + `setBeamTarget(null)`.
- `DragonRespawnStage$3`(SUMMONING_PILLARS): `time % 40 == 0` 이면 빔 타깃 갱신,
  `time % 40 == 39` 이면 21³ 박스 `removeBlock(pos, false)` →
  `level.explode(null, cx+0.5, height, cz+0.5, 5.0F, ExplosionInteraction.BLOCK)` →
  `new EndSpikeFeature(List.of(spike), true, Optional.of(new BlockPos(0,128,0))).place(...)`.
- `ServerExplosion.explode()` = `gameEvent(EXPLODE)` → `calculateExplodedPositions()` →
  **`hurtEntities()`** → `interactWithBlocks()` → `createFire()`. 엔티티 피해를 **동기적으로** 적용한다.
- `EndCrystal.hurtServer` = `isInvulnerableToBase` → `remove(KILLED)` →
  `!source.is(IS_EXPLOSION)` 일 때만 `level.explode(this, …, 6.0F, false, BLOCK)` →
  `onDestroyedBy` → `fight.onCrystalDestroyed`.

**저장소**: `fight.rs:871-913` 의 `SummoningPillars` 가 바닐라와 같은 순서(블록 제거 →
`level.explode(None, None, pos, 5.0, decay)` → `live::place_spike`)로 구현돼 있다.
`crystal.rs:246` 의 `let explodes = !env.types.is(source.kind, tag::IS_EXPLOSION);` 도 바닐라와 일치한다.

**확인된 구조적 차이**: 저장소는 폭발의 엔티티 피해를 `level.output.explosion_hurts` 에 **지연**
큐잉하고(`level/explosion/hurt.rs:212`, 크리스탈도 `crystal = kind == entity_ids::END_CRYSTAL` 로 포함)
나중에 몹 시스템이 적용한다(`soulshale-test/src/game_world/tick.rs:365` 의 `explosion_hurts()`,
`soulshale-server` 의 `apply_explosion_hurts`). 따라서 `place_spike` **이후에** 기둥 크리스탈이
파괴된다(바닐라는 그 반대). 다만 피해원이 `IS_EXPLOSION` 이므로 `explodes = false` 이고,
이 차이만으로 보고된 증상(재생성 기둥과 베드락 파괴)을 코드로 재현하지 못했다.

**재현 시험**: `mob::boss::dragon::fight::tests::a_rebuilt_pillar_survives_the_explosion_that_clears_it`.
`spikes_for_seed(7)` 의 첫 기둥 위에 크리스탈을 올리고 `stage_tick(SummoningPillars, …, 39)` 을
직접 호출해 `removeBlock` → `level.explode` → `live::place_spike` 를 실행한 뒤, 큐잉된
`explosion_hurts` 를 `hurt_crystal` 로 적용한다. 확인하는 것:

1. 재생성된 기둥의 흑요석과 새 크리스탈 아래 베드락이 `place_spike` 직후에 이미 놓여 있다.
2. 폭발 피해 큐에 **옛 크리스탈**이 들어 있다.
3. 피해를 적용하면 옛 크리스탈만 죽는다.
4. 재생성된 기둥 위에 새 크리스탈이 정확히 1개 살아 있다.
5. 큐잉된 피해가 재생성된 흑요석과 베드락을 건드리지 않는다.

**결과: 통과.** 저장소의 현재 코드(beta.14)로 보고된 증상은 재현되지 않는다.
`explosion_hurts` 의 피해원은 `mobs.rs:1343` 의 `(direct, _) => DamageSource::of(env.types.explosion)`
이고, `load_damage_types` 가 `minecraft:tags/damage_type/is_explosion.json`
(`fireworks` / `explosion` / `player_explosion` / `bad_respawn_point`)을 읽어 `IS_EXPLOSION` 을
설정하므로 `hurt_crystal` 의 `explodes = !is(IS_EXPLOSION)` 은 `false` 다. 크리스탈이 6.0 으로
재폭발하는 경로가 없다.

**변이 시험**: `hurt_crystal` 의 `explodes` 를 `true` 로 고정하면 이 시험이
`assertion left == right failed: the queued damage left the rebuilt obsidian alone /
left: BlockId(0) / right: BlockId(237)` 로 **FAILED** 한다 — 재생성된 흑요석이 공기가 된다.
즉 **리포트된 증상은 정확히 이 분기가 잘못 true 가 되는 경우에 발생한다.**
복원 후 다시 통과한다. 이로써 (a) 현재 구현이 올바르고 (b) 시험이 그 분기를 실제로 감시한다는
두 가지가 함께 확인된다.

**남은 차이는 순서뿐이다**: 바닐라는 `hurtEntities()` 를 `interactWithBlocks()` **앞에** 실행해
옛 크리스탈이 죽은 뒤 `place_spike` 가 새 크리스탈을 만든다. 저장소는 `place_spike` 뒤에 피해가
적용되어 같은 틱 안에 두 크리스탈이 겹친다. 이 겹침은 같은 틱 안에 정리되므로 관측되는 블록
상태에는 영향이 없다.

**미해결**: 리포트는 beta.13(`fb6de0a`) 기준이고 댓글이 없다. beta.14 에서 고쳐졌는지 여부는
상류가 확인해 주지 않았다. 바닐라 서버로 리스폰 시나리오를 녹화해 잔여 차이를 실제로 확인하는
작업(`cargo xtask golden regen`)은 수행하지 않았다.

---

## 6. 회귀 검증

| 시험 | 결과 |
|---|---|
| `cargo test --workspace --lib --no-fail-fast` | **EXIT=0, 1211 passed / 0 failed / 15 ignored** (`soulshale-game` 577 passed / 11 ignored — #14·#12·#8·#13 시험 4개를 포함한 최종 수치) |
| `cargo test -p soulshale-game --lib the_end_spawns_ender_men` | ok (엔더맨 71마리) |
| `cargo test -p soulshale-game --lib a_rebuilt_pillar_survives_the_explosion_that_clears_it` | ok (변이 `explodes = true` 시 FAILED 확인) |
| `cargo test -p soulshale-game --lib illager` | 13 passed / 0 failed |
| `cargo test -p soulshale-test --profile release-fast --test parity` (Fast 티어) | **EXIT=0, 545개 시나리오 전부 ok, 실패 0** |

Fast 티어 회귀는 beta.14 머지 + Desperado 브랜딩 + #14/#12 수정 이후의 첫 전체 회귀다.
**Bulk 티어(126개)는 실행하지 않았다** — 골든 캐시가 필요하고 이 환경에서 한 번도 돌려보지 못했다.

---

## 7. 새로 발견한 바닐라 차이 (미수정, 기록만)

`ServerLevel.isRightDistanceToPlayerAndSpawnPoint` 는
`level.getRespawnData().dimension() == level.dimension()` 일 때만 스폰 지점 24 블록 제한을 적용한다.

저장소 `crates/soulshale-server/src/world.rs:1068-1070`:
```rust
let (spawn, _) = effective_spawn(level, self.players.level.spawn);
let spawn_point = (self.dimension == "minecraft:overworld")
    .then(|| soulshale_base::BlockPos::containing(spawn.x, spawn.y, spawn.z));
```

| 리스폰 차원 | 현재 차원 | 바닐라 | 저장소 |
|---|---|---|---|
| 오버월드 | 오버월드 | 적용 | 적용 |
| 오버월드 | 엔드 | 미적용 | 미적용 |
| 엔드 | 오버월드 | 미적용 | **적용** |
| 엔드 | 엔드 | 적용 | **미적용** |

즉 리스폰 차원이 엔드로 설정된 경우(엔드에서 `/spawnpoint`, 엔드에서 사망 후 리스폰) 두 방향 모두
바닐라와 다르다. 또한 `effective_spawn` 이 리스폰 차원이 아니라 **현재 차원의 레벨**로 월드 경계
보정을 계산한다. 둘 다 스폰 위치를 늘리거나 줄이는 방향 모두에 영향을 주므로,
parity 골든으로 확인하기 전에는 손대지 않는다.

---

## 8. 남은 문제 · 미검증

- **#13 재현 불가** — 저장소 코드(beta.14)로 보고된 증상이 재현되지 않는다(재현 시험 통과).
  남은 것은 `hurtEntities()` 의 순서 차이와, 바닐라 서버로 리스폰 시나리오를 녹화해
  잔여 차이를 실제로 확인하는 작업이다.
- **#8 의 무리 크기 분포 미측정** — 코드 차이는 없지만 바닐라 서버와의 동일 시드 분포 비교는
  수행하지 않았다.
- **#6 의 `setPose` 미적용** — 별도 과제.
- **§7 의 스폰 지점 차원 비교** — 별도 과제.
- **Bulk 티어 parity 126개 미실행** — 골든 캐시 필요.
- **릴리스 파이프라인 전체 미검증** — `.github/workflows/*.yml`, `Dockerfile`, `scripts/release/*`,
  `scripts/install.sh`, `scripts/release/sign-windows.ps1` 는 한 번도 실행하지 않았다.
- **Docker Hub 이미지 없음** — `xtask/src/egg.rs` 의 `REPOSITORY = "gdlls/desperado"` 는 아직
  존재하지 않는 저장소.
- **Windows 코드 서명 불가** — `sign-windows.ps1` 은 상류의 Certum 인증서와 TOTP 비밀을 전제.
- **손대지 않은 상류 운영 인프라** — `scripts/release/publish.sh`, `scripts/testserver/*`
  (`/opt/soulshale/<port>/soulshale` 로 빌드 산출물을 옮김 — 지금은 `desperado` 가 빌드되므로 깨짐),
  `xtask/src/bench/*` 의 서버 식별자 `"soulshale"`, `benchmarks/` 결과 JSON.
- **알려진 디버전스 5건** — `mob_raid_first_wave`(tick 551), `pillars_of_fortune`·`_fuzz1`·`_fuzz2`
  (tick 1), `player_death_drops_all_slots`(tick 21).
- **커버리지 한계** — 671개 시나리오가 바닐라 게임플레이 명령어의 71.5 % 만 실행한다.
- **원격 벤치마크 서버·샘플링 프로파일러 없음**, **바닐라/Paper 와의 동일 조건 성능 비교 없음**,
  `weak.rs` 는 여전히 Linux 전용, `scale_bench` 는 `network(false)`.
