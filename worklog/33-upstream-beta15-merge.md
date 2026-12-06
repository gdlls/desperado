# 33. 상류 v0.1.0-beta.15+mc26.3 머지

커밋 `05114e2b`. 상류 `upstream/main` `9aa87161`("Land fix/788-paper-values")를 머지했다.
머지 전 우리는 상류보다 137 커밋 뒤처지고 16 커밋 앞선 상태였다.

## 1. 목적

사용자 방향: "Soulshale 얘네가 계속 새로 버전을 내잖아 우리의 그 장점들은 유지하면서 그것도 계속
따라가줘". 즉 상류의 새 릴리스를 따라가되, Desperado 의 optimizations 를 잃지 않는다.

## 2. 상류 변경 요약

`beta.14..beta.15` = 486 files, +24 980 / −4 710. 주요 항목:

- `#691` spread-500, chunk urgency, idle-class compute workers, Pterodactyl egg
- `#194` Tile mode zones — 파티션 분할 비용 상한, 파티션별 sweep
- `#762` bench gate, `#787`/`#780`/`#769` events round 6/7/8
- `#785`/`#788` paper values, `#783` egg precedence, `#763` iris

엔티티 저장이 파티션 구조로 바뀌었다: `EntityStore` 가 `entity/store.rs` 로 옮겨가고
`rows: Locator` + `parts: Vec<CorePart>` 가 들어왔다. `Entities` 의 `mobs`/`players` 필드가
사라지고 `all_mobs()` / `all_mobs_mut()` / `all_players()` 순회로 바뀌었다.

## 3. 충돌 8개와 해결

| 파일 | 결정 |
|---|---|
| `crates/soulshale-game/src/block/container.rs` | **ours**. `recheck_open` 의 섹션 인덱스 질의(`for_each_of_kinds_in(&area, &VIEWERS, …)`)를 유지하고, 상류의 `all_players()`/`all_mobs()` 전체 순회 + `near` 클로저를 버렸다. 상류 `near` 는 `area` AABB 교차 검사와 같은 의미이고, `for_each_of_kinds_in` 은 상류 코드(`piston/moving.rs:810`, `mob/common.rs:297,579`)에서도 계속 쓰이므로 새 구조에서도 유효하다. |
| `crates/soulshale-game/src/mob/boss/dragon/crystal.rs` | **ours + 상류 추가분 이식**. 주석만 다른 ours 를 택하되, 상류가 새로 넣은 `forced_hit`(Paper `Projectile.hitEntity`)을 다시 이식했다. 빠뜨리면 `mob/projectile/plugin_hit.rs:145` 가 컴파일되지 않는다. |
| `crates/soulshale-server/src/players/joining.rs` | 상류의 파티션 순회 루프 + 우리 `collide_part` 비용 누적. `AHEAD_PART` → `ahead_part()`. |
| `crates/soulshale-server/src/survival.rs` | 상류의 파티션 순회 + `inside_ahead_part`, 우리 `walked` 누적 + `note_walks_worked_out`. |
| `crates/soulshale-server/src/compute.rs` | `timed(|| { let _game = bind_game_data(game); catch_unwind(…) })` — 상류의 game-data 바인딩과 우리 파트 타이밍을 모두 유지. |
| `crates/soulshale-game/src/player/movement.rs` | 상류의 entity-solids 충돌(`ctx.solids`, `input.collide(blocks, &solids)`) 구조 안으로 우리 카운터를 재삽입. `AHEAD_SOLIDS` 정적 카운터 추가, `ahead_stats()` 3값 → 4값. |
| `crates/soulshale-test/src/server_world.rs` | **둘 다 유지**: `with_phase_threads` + `zone_rounds`. |
| `crates/soulshale-test/src/stream_identity.rs` | `use crate::phase_threads::PhaseThreads;` → `pub use`. 우리는 구조체를 `phase_threads.rs` 로 옮겼고 상류는 같은 자리에 `pub` + `#[allow(missing_debug_implementations)]` 만 붙였으므로, 상류가 새로 추가한 `zone_identity.rs` 가 깨지지 않도록 재-export 로 맞췄다. |

`README.md`, `crates/soulshale/src/runtime.rs`, `xtask/src/egg.rs`,
`deploy/pterodactyl/egg-soulshale*.json`, `mob/fam/illager/mod.rs` 는 이전 세션에서 해결돼
있었다(브랜딩은 상류의 새 설명 문구 + 우리 이름을 합치고, 주석만 다른 곳은 ours).

### 우리 optimizations 의 재이식

- `crates/soulshale-world/src/entity/store.rs` — 상류가 파일을 옮기면서 사라진 **UUID별 중복
  카운터**(`worklog/10`)를 새 `Locator` 구조 위에 다시 이식했다. `duplicate_uuids: usize` →
  `duplicates: FxHashMap<u128, u32>`, `index_uuid`, `unindex_duplicate`,
  `DUPLICATE_SCANS` thread_local + `duplicate_scans()`/`reset_duplicate_scans()`, 테스트 5개.
  `the_index_names_a_live_holder_and_counts_the_others` 는 행 순서에 의존하지 않도록 불변식
  검사로 다시 썼다.
- `crates/soulshale-world/src/entity/zone.rs` — `join_zone` 의 중복 카운터 2곳을
  `index_uuid` + `zone.duplicates.drain()` 합산으로 이식.

### 컴파일 오류 3건

1. `plugin_hit.rs:145` — `crystal::forced_hit` 없음(위에서 이식).
2. `level.entities.mobs` 없음 — 우리 테스트 3개 파일(`container.rs`, `mob/nav/tests.rs`,
   `mob/spawn/tests.rs`)을 `all_mobs()`/`all_mobs_mut()` 로 이관.
3. `scale_bench.rs:719` — `ahead_stats()` 가 4값이 된 것을 `ahead_counters()`/`ahead_line()`
   에 반영(`[u64; 4]` → `[u64; 5]`, `solids` 출력 추가).

## 4. MobData 크기 한계 초과 — 우리 최적화의 대가

머지 후 첫 `soulshale-game --lib` 에서 `mob::size_tests::mob_data_size` 가 실패했다:

```
MobData grew to 1888 bytes (limit 1856)
```

원인은 우리 쪽이었다. `worklog/15` 의 goat 롱점프 Fenwick 최적화가
`fam::brainy::State::jump_candidates` 를 `Vec<(BlockPos, i32)>`(24 B)에서 다섯 필드짜리
`JumpCandidates`(72 B)로 바꿨다. `brainy::State` 는 `fam::Ext` 이넘의 `Brainy` 변형에 **인라인**으로
들어가므로(다른 큰 가족은 `Box` 로 감싸져 있다) 이 48 B 는 **세계의 모든 몹**이 지불한다.
머지 전에는 `MobData` 가 한계 안이었지만, 상류가 `brainy::State` 에 `barter_items`/`interest_items`
(`Vec<u16>` 2개)를 추가하면서 한계를 넘었다.

**수정**: `JumpCandidates` 를 `Option<Box<Tree>>` 핸들로 바꿨다. 호출부(`goat.rs` 8곳)는 그대로이고
메서드 이름·의미도 그대로다. 모든 몹이 지불하는 크기가 24 B 에서 8 B 로 줄었으므로, 결과적으로
`MobData` 는 상류보다 16 B 작아졌다. `mob_data_size` 는 다시 통과한다.

이 수정은 **한계를 올려서 통과시킨 것이 아니다.** 한계는 `MobData` 가 "모든 몹이 필요로 하는
상태"만 담도록 지키는 장치이고, goat 의 Fenwick 트리는 그 범주가 아니다.

**미검증**: 박싱이 goat 롱점프 경로의 성능에 미치는 영향은 측정하지 않았다. goat 한 마리당
후보 목록을 채울 때 `Box` 할당 1회가 늘고 `pick` 마다 포인터 역참조 1회가 든다. `worklog/15` 의
4.23× 는 O(n²) → O(log n) 에서 나온 것이라 영향이 없을 것으로 예상하지만 **측정하지 않았다.**

## 5. 검증

| 항목 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | EXIT 0 |
| `cargo test -p soulshale-game --lib` | 580 passed / 0 failed / 11 ignored (59.56 s) |
| `cargo test -p soulshale-server --lib` | 127 passed / 0 failed (3.38 s) |
| `cargo test -p soulshale-test --lib --no-fail-fast` | 10 passed / 0 failed (1.68 s) |
| parity `fast_scenarios` (`release-fast`) | 697 시나리오 ok, test result ok (138.66 s), EXIT 0 |

parity 누적 간헐 실패(16회 중 1회)는 이번에도 재현되지 않았다. 이번 실행이 17번째다.

남은 경고 1건: `crates/soulshale-server/src/budget.rs:569` 의 `cgroup::memory_limit` 이
Windows 에서 dead code. 이 파일은 상류와 같으므로(우리 변경 없음) 상류의 Windows 조건 문제이고,
고치지 않았다.

## 6. 성능: 머지 전/후 ABBA 10쌍

`200p/200m`, `TICKS=200`, `WARMUP=20`, `HELPERS=7`, `SOULSHALE_BENCH_SPLIT_BATCHES` 끔.
A = 머지 전 `scale_bench-5f2edc78b44d185e.exe`(`17de146b`), B = 머지 후
`scale_bench-4f4e56e61cc8ff03.exe`(`05114e2b`). 홀수 라운드는 A→B, 짝수 라운드는 B→A.

| 라운드 | old ms | new ms | 차이 |
|---:|---:|---:|---:|
| 1 | 2.998 | 3.126 | +4.27 % |
| 2 | 3.014 | 3.106 | +3.05 % |
| 3 | 3.061 | 3.180 | +3.89 % |
| 4 | 3.655 | 3.720 | +1.78 % |
| 5 | 3.122 | 3.117 | −0.16 % |
| 6 | 3.116 | 3.206 | +2.89 % |
| 7 | 3.041 | 3.318 | +9.11 % |
| 8 | 3.440 | 3.082 | −10.41 % |
| 9 | 3.594 | 3.783 | +5.26 % |
| 10 | 3.633 | 3.836 | +5.59 % |

- old 평균 3.2674 ms, new 평균 3.3474 ms, **차이 +2.45 %**.
- 새 트리가 느린 쌍 8 / 10.
- 개별 쌍의 차이는 −10.41 % ~ +9.11 % 로 흩어진다.

**결론: 확정된 회귀라고 말할 수 없다.** 방향은 8/10 으로 새 트리가 느린 쪽이지만, 크기 2.45 % 는
이 기계의 산포(개별 쌍 ±10 %) 안이다. `worklog/26` 의 기준("15 % 미만의 효과는 4회 반복으로 확정
불가")을 그대로 적용하면, 이 차이를 확정하려면 더 조용한 기계나 훨씬 많은 쌍이 필요하다.
**원인 귀속도 하지 않았다** — 상류의 파티션 엔티티 저장, `all_mobs()` 순회, `container.rs` 의
우리 질의 유지 등 후보가 여럿이지만 구분할 측정 수단이 없다.

라운드 4, 9, 10 은 라운드 1–3, 5–8 보다 전체적으로 느리다(3.6–3.8 ms 대 3.0–3.2 ms). 스윕 도중
기계 부하가 바뀐 구간이며, 두 구간을 합치지 않고 그대로 쌍 비교만 했다.

### 불변 확인

- 상태 해시 `4072363763513fbe` — 20회 실행 전부 동일(머지 전 기준선과 같다).
- 패킷 3 205 876개 / 56 423 615 바이트 — 20회 전부 동일.
- `ahead:` 219.0 collisions/tick worked out ahead, 219.0 taken (100.0 %), 2.0 worked out again,
  0.0 with no answer ahead, **0.0 with entities in the way**(새 필드). 미리 계산 경로의 명중률은
  머지 후에도 100 % 다.
- `ahead-cost` take 0.053–0.070 ms/tick, collide 0.256–0.298 ms/tick — 머지 전과 겹친다.

## 7. 상류 이슈 #8 — 엔드 엔더맨 무리 크기

열린 이슈는 #8 하나뿐이다. reporter `kylianpl` 의 원래 문제(엔드 메인 섬에 엔더맨이 거의 없다)는
beta.13 에서 고쳐졌다고 본인이 보고했지만, 이슈를 열어 둔 이유는 다르다:

> wiki 는 "Endermen spawn commonly in groups of four anywhere in the End dimension" 이라고 하는데,
> Mojang 서버에서는 3~2 마리 무리로 나오는 것 같고, Soulshale 은 3, 2, 또는 1 마리 무리를 더 자주
> 내는 것 같다. 편향인지 불운인지 아직 문제인지 모르겠고, 양쪽 코드도 보지 않았다.

**조사 결과: 우리 코드와 바닐라 사이에 구조적 차이가 없다.**

1. **바닐라 데이터(1차 출처)** — 추출된 바닐라 팩
   `target/vanilla-cache/vanilla/33680f5f…/data/minecraft/worldgen/biome/` 의 End 바이옴 5개
   (`the_end`, `end_highlands`, `end_midlands`, `end_barrens`, `small_end_islands`) 전부:

   ```
   monster : type=minecraft:enderman weight=10 count=4
   ```

   `count` 가 평문 숫자이므로 `IntProviders.CODEC` 은 `ConstantInt` 로 디코딩한다.
   `javap -p -c net.minecraft.util.valueproviders.ConstantInt` 로 확인한 `sample` 은
   `iload_0; ireturn` — 난수를 **뽑지 않는다**. 우리 `spawn_entry` 는 평문 숫자를
   `(n, n, constant: true)` 로 매핑하고 `sample_count` 는 `self.min` 을 그대로 돌려준다. 같다.
   `spawn_costs` 는 5개 바이옴 모두 `{}` — 에너지 예산 거부는 없다.

2. **바닐라 바이트코드(1차 출처)** — `javap -p -c net.minecraft.world.level.NaturalSpawner`
   (26.3, `server-26.3.jar`)의 `spawnCategoryForPosition`:
   - 바깥 루프 3회, 안쪽 루프 `k < max`.
   - `max = Mth.ceil(random.nextFloat() * 4.0F)` — 바깥 루프마다 새로 뽑는다.
   - `spawnerData == null` 이면 `getRandomSpawnMobAt` → 비면 안쪽 루프 탈출, 아니면
     `max = spawnerData.count().sample(random)` = 4.
   - `isValidSpawnPostitionForType` 실패 → `continue`, `SpawnPredicate`(에너지 예산) 실패 → `continue`.
   - `getMobForSpawn` 이 null → 메서드 전체 `return`.
   - `snapTo` → `isValidPositionForMob` 실패 → `continue`.
   - `finalizeSpawn` → `totalSpawned++`, `groupSpawned++` → `addFreshEntityWithPassengers` →
     `afterSpawn`.
   - `if (totalSpawned >= mob.getMaxSpawnClusterSize()) return;`
   - `if (mob.isMaxGroupSizeReached(groupSpawned)) break;`

   우리 `natural.rs::spawn_category_for_chunk` 은 이 순서를 그대로 따른다.

3. **무리 상한** — `javap` 으로 확인: `Mob.getMaxSpawnClusterSize()` = `iconst_4`,
   `Mob.isMaxGroupSizeReached(int)` = `iconst_0; ireturn`(**항상 false**).
   `Enderman` 도 `Monster` 도 둘 다 오버라이드하지 않는다. 우리
   `max_spawn_cluster_size(Kind::Enderman)` = 4(기본값), `fam::is_max_group_size_reached` 는
   `TropicalFish` 만 오버라이드하고 그 밖에는 `false`. 같다.

4. **차원 타입** — `data/minecraft/dimension_type/the_end.json`:
   `ambient_light 0.25`, `monster_spawn_block_light_limit 0`, `monster_spawn_light_level 15`,
   `has_skylight true`, `has_fixed_time true`. `worklog/23` 의 대조표와 같다.

**따라서 nominal 무리 크기는 언제나 4이고, 4 미만인 무리는 배치 거부에서만 나온다. 바닐라도
똑같이 거부한다.** wiki 의 "groups of four" 는 상한이지 관측값이 아니다.

**미해결**: reporter 의 주장은 "분포"에 대한 것이고, 우리는 **양쪽 분포를 모두 측정하지 않았다.**
우리 쪽 분포는 `#[cfg(test)]` 계측(시도 수, 거부 사유, 무리 크기 히스토그램)을 넣으면 싸게 잴 수
있다. 바닐라 쪽은 이 기계에 있는 Mojang `server.jar`
(`target/vanilla/26.3/server.jar`)와 JDK 25 로 실제 서버를 띄워야 하는데, 엔드 스폰은 플레이어가
24–576 블록 안에 있어야 하므로 클라이언트 접속 경로가 필요하다. **이번 세션에서는 하지 않았다.**

정직하게 말하면: reporter 는 "편향인지 불운인지 모르겠다"고 스스로 썼고, 우리는 구조적 차이를
찾지 못했다. **재현되지 않은 이슈로 보고한다.**

## 8. 남은 문제

- 머지 후 벽 시간이 +2.45 %(방향 8/10) — 확정하지 않음. 원인 미귀속.
- `JumpCandidates` 박싱의 goat 경로 성능 영향 — 미측정.
- #8 의 무리 크기 분포 — 양쪽 미측정.
- parity 간헐 실패 16회 중 1회 — 여전히 미해결(이번이 17번째 통과).
- 검증자 Critical 격차 4건(§3 참조 서버 차등 시험·명세 독립 퍼징·프로퍼티 기반 시험·실제 클라이언트
  종단 시험, §4/§5 재평가, §6 핵심 아키텍처 구현) — 미해결.
- High 격차 3건(§10 성능 수치, §7 핫스팟, §9 퍼징·동시성·장애 주입) — 미해결.
- `deliver` 측정 경로, `FanOut jobs > 1` 시나리오, 청크 생성 처리량·저장 지연 — 미확보.
- 릴리스 파이프라인 전체 미검증, Docker Hub 이미지 없음, Windows 코드 서명 불가.
- 알려진 디버전스 5건, 커버리지 71.5 % — 그대로.
