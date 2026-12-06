# worklog/42 — 벽 타는 거미의 근접 경로 재계산 (차등 퍼징 디버전스 1건 수정) + 속성 기반 시험

## 1. 목적

두 가지 작업을 기록한다.

1. **§3 명세 독립 차등 퍼핑**(`cargo xtask parity fuzz`)이 찾은 디버전스 `fuzz_1` 의 원인
   규명과 수정. 이 디버전스는 이전 세션에서 "원인 미확정" 으로 남아 있던 §3 Critical 항목이다.
2. 같은 세션에 만든 **속성 기반 시험** `crates/soulshale-test/tests/properties.rs`
   (커밋 `1980afcc`, 미푸시).

## 2. 속성 기반 시험 (커밋 `1980afcc`)

`cargo-fuzz` 가 이 기계에 설치되어 있지 않아 실행되지 않던 `fuzz/fuzz_targets/` 의 9개 표적을,
같은 불변식의 **결정적 SplitMix64 시험**으로 포팅했다. 새 의존성은 없다
(`proptest` / `quickcheck` 를 넣지 않았다 — 시스템 소프트웨어 설치는 명시적 승인 없이 진행하지
않는다).

| 시험 | 횟수 | 불변식 |
| --- | --- | --- |
| `random_bytes_never_panic_in_any_packet_set` | 40 000 × 9 패킷 집합 | 위조 길이 접두어 포함, 패닉 없음 |
| `a_known_packet_id_with_a_random_body_never_panics` | 40 000 | 알려진 패킷 id + 임의 본문, 패닉 없음 |
| `a_framed_body_comes_back_unchanged` | 6 000 | 압축 임계값 `[-1,0,1,16,64,256,1024]`, 암호화, 왕복 동일 |
| `frames_come_back_in_order` | 600 | 임의 크기로 잘라 넣어도 순서 보존 |
| `random_bytes_never_panic_in_the_frame_decoder` | 40 000 | 상태 5개, `frame.len() <= limits.max_uncompressed` |
| `accepted_nbt_is_a_fixed_point_of_its_encoding` | 3 000 | 수락된 NBT 는 자기 인코딩의 고정점 |
| `random_bytes_never_panic_in_the_nbt_reader` | 40 000 + 2048 중첩 위조 | 패닉 없음 |
| `formatted_snbt_parses_again` | 60 000 | 포맷된 SNBT 가 다시 파싱된다 |

**전역 할당 가드 `Bounded`**: `MAX_ALLOC = 64 MiB`(가장 큰 패킷 본문
`compress::MAX_UNCOMPRESSED = 8 MiB` 의 8배). 한 번의 할당 요구가 상한을 넘으면 stderr 핸들에
직접 쓰고(`eprint!` 는 libtest 캡처에 묻힌다) `std::process::abort()` 한다. 스레드 로컬
`CONTEXT` 에 `context(&[&str])` 로 현재 디코딩 입력을 기록해 위반 시 지목한다.

**검증**

- `cargo test -p soulshale-test --test properties -- --test-threads=1` → **8 passed, 11.26 s**
- `cargo clippy -p soulshale-test --test properties --no-deps` → 경고 0건, EXIT 0
- `cargo check --workspace --all-targets` → EXIT 0
- 변이 시험: `MAX_ALLOC = 1024` 로 낮추면 `a_framed_body_comes_back_unchanged` 가
  "an allocation of 1216 bytes was requested" 로 즉시 중단 → 가드가 실제로 동작한다.

### 2.1 정정 — 32 GiB 할당 사건은 엔진 취약점이 아니었다

첫 실행에서 `a_known_packet_id_with_a_random_body_never_panics` 가
"memory allocation of 34359738368 bytes failed"(32 GiB)로 죽고 작업 집합이 8.5 GiB 까지 늘었다.
처음에는 **엔진 디코더의 무한정 할당 취약점**으로 의심했으나, 백트레이스 계측 결과
**제 시험 생성기의 버그**였다: `Rng::varint` 가 `i32` 에 산술 시프트(`v >>= 7`)를 써서 음수에서
0 이 되지 않아 무한 루프 → `Vec::push` 가 32 GiB 까지 증가. `u32` 논리 시프트로 고쳤다.

이 과정에서 **엔진 디코더는 40 000 × 9 회 입력에서 64 MiB 를 넘는 할당을 한 번도 요구하지
않았다**는 것이 확인되었다(할당 가드가 통과). 즉 엔진 취약점이 아니었고, 가드가 제 자신의 버그를
잡았다.

## 3. 디버전스

`cargo xtask parity fuzz --count 8 --jobs 4` (`SOULSHALE_PARITY_PROFILE=release-fast`) —
시드 8개 중 `fuzz_1` 만 divergence. 축소는 2400 초 한도에서 14라운드째에 타임아웃되어
`found/` 가 비었다. 축소 산출물은 `C:\soulshale-target\fuzz1-work-backup`(306 파일)에 백업했다
(`xtask::driver_to` 가 실행마다 `root/target/parity-fuzz` 를 `remove_dir` 하므로 필수).
`--replay` 로 재생해 `fuzz_1_r12_0: diverges at tick 74: m0 (minecraft:spider): rng` 를 확정했다.

저장소에 시나리오로 고정했다.

- `crates/soulshale-test/scenarios/spider_rng_after_player_fall.json` (5 191 B, 신규)
- `crates/soulshale-test/goldens/scenarios/spider_rng_after_player_fall.json` (53 439 B, 신규,
  바닐라 골든, 프레임 75개 = 틱 0..74)
- `crates/soulshale-test/goldens/scenarios/KEYS.toml` (수정)

단일 시나리오 재현은 parity 러너로 0.5 s 다.

```
tick 74 m0 (minecraft:spider): rng 206946701130490, expected 231020466371915
```

위치·속도·목표·경로·체력은 전부 일치하고 **RNG 상태만** 다르다. divergence 기록
(`scenarios/divergences/*.toml`)은 **쓰지 않았다** — 수정 후 시나리오가 통과하기 때문이다.

## 4. 원인 분석

### 4.1 정정 — `tick_selector` 는 바닐라와 일치한다 (가설 폐기)

이전 세션의 요약은 "바닐라 `GoalSelector.tick()` 에는 `goal.tick()` 호출이 전혀 없다"고
정리했고, 우리 `goals::tick_selector` 이 끝에서 `tick_running(t, which, true)` 로 실행 중인 모든
목표를 틱하는 것이 구조적 차이라고 의심했다. **이것은 틀렸다.**
`net.minecraft.world.entity.ai.goal.GoalSelector.tick()` 바이트코드 오프셋 259-261:

```
259: aload_0
260: iconst_1
261: invokevirtual #159   // Method tickRunningGoals:(Z)V
264: return
```

바닐라도 `tick()` 끝에서 `tickRunningGoals(true)` 를 호출한다. 우리 구현과 **일치**한다.
`Mob.serverAiStep()` 도 확인했다: `full` 분기는 `targetSelector.tick()` → `goalSelector.tick()`,
`!full` 분기는 `tickRunningGoals(false)` 두 번. 우리 `living.rs:1044-1091` 과 같다.

`MeleeAttackGoal.requiresUpdateEveryTick()` = `true` (오프셋 204-207, `iconst_1; ireturn`).
따라서 근접 목표는 두 분기 모두에서 틱된다 — 바닐라도 매 틱이다.

### 4.2 난수 한 개 단위 추적

추측을 멈추고 결정적 계측을 넣었다. `LegacyRandom::next_bits` 가 난수 한 개마다
`(위상, 호출 전 상태, bits)` 를 남기고, `mob::tick` 이 틱 경계의 상태를, `server_ai_step` 이
`tick_count / network_id / id_based / full` 을 남긴다. 위상은 `base_tick`=2, `ai_step`=3,
`server_ai_step`=4, `tick_selector`=5/6, `tick_running`=7/8, `can_continue`=9, `can_use`=10,
`melee_tick`=11, `nav::tick`=12, `custom_server_ai_step`=13, `mob_attack`=14.

틱 69 의 우리 엔진:

```
TICK 69 begin state=252037406718066
DRAW phase=2 seed=252037406718066 bits=31      <- base_tick 의 주변 소리 난수
AISEP tick_count=69 net_id=2 id_based=71 full=false
MELEE n=34 recalc=0 sees=true follow=true zero=false dist2=13.406092752108943
    pathed=(11.8650,-59.6946,7.8650) target=(14.4450,-60.0000,10.4450) rng=199757971600533
DRAW phase=11 seed=199757971600533 bits=31     <- melee_tick 의 nextInt(7)
TICK 69 end state=59013704204668
```

- `phase=2` 의 난수는 `living.rs:348` 의 `m.random.next_int_bounded(1000)` —
  `Mob.baseTick()` 의 주변 소리 난수다. 바닐라도 `Mob.baseTick()` 오프셋 17-55 에서
  `isAlive()` 이면 `random.nextInt(1000) < ambientSoundTime++` 를 뽑는다. **위치가 같다.**
- 틱 69 는 `full=false` 이다. 그래서 `canContinueToUse` / `canUse` 는 평가되지 않고
  `tickRunningGoals(false)` 만 돈다. 추적 전체에서 `phase=9` / `phase=10` 난수는 틱 69 에 없다.
- `melee_tick` 의 재계산 분기는 `dist2 >= 1.0` 에서 **단락**되므로 `nextFloat()` 를 뽑지 않는다.
  즉 틱 69 의 재계산은 `nextInt(7)` **1회**다. (이전 세션이 "2회"로 오해한 지점이다.)

바닐라 틱별 난수 소비 횟수(골든의 프레임별 `rng` 를 LCG 전이로 역산):

```
틱 68: 2회   틱 69: 2회   틱 70: 1회   틱 71: 1회   틱 72: 1회   틱 73: 1회   틱 74: 1회
```

우리 엔진은 틱 74 에 **2회** 뽑는다(`phase=2` 1회 + `phase=11` 1회). 바닐라는 1회.
즉 **바닐라의 근접 목표는 틱 74 에 경로를 재계산하지 않았다.**

### 4.3 `nextInt(7)` 의 값과 재계산 카운트

`LegacyRandom` 은 Java `java.util.Random` 의 48비트 LCG
(`MULTIPLIER = 0x5DEEC_E66D`, `INCREMENT = 0xB`, `MASK = 2^48-1`)다. `next_bits(31)` =
`(state' >> 17) as i32`, `nextInt(7)` = `bits % 7` + 거부 표본.

| 호출 전 상태 | 다음 상태 | `bits` | `bits % 7` |
| --- | --- | --- | --- |
| `252037406718066` | `199757971600533` | `1524032376` | **6** |
| `199757971600533` | `59013704204668` | `450238832` | **1** |

우리 엔진은 틱 69 의 **두 번째** 난수로 `nextInt(7)` 을 뽑아 **1** 을 얻고
`recalc = 4 + 1 = 5` 가 된다. 틱 70~74 에 매 틱 1씩 줄어 틱 74 에 0 이 되어 재계산한다.

바닐라가 틱 74 에 재계산하지 않으려면 틱 69 의 `recalc` 이 5 보다 커야 한다. 보너스는
`d > 1024 → +10`, `d > 256 → +5`, `!moveTo → +15` 뿐이다. `d ≈ 13.4` 이므로 앞의 둘은 아니다.
`4 + 1 + 15 = 20` 이면 틱 74 에 `20 - 5 = 15 > 0` 이 되어 재계산이 없다.
**즉 바닐라의 `moveTo` 는 틱 69 에 `false` 를 반환했다.**

### 4.4 바닐라 골든의 경로가 바뀌지 않았다

바닐라 골든 프레임의 거미 `path` 는 틱 66~74 내내 동일하다.

```json
"path":{"to":[11,-60,7],"next":1,"reach":true,
        "nodes":[[8,-57,5,"WALKABLE"],[9,-60,6,"WALKABLE"],
                 [10,-60,7,"WALKABLE"],[11,-60,7,"WALKABLE"]]}
```

틱 69 에 표적이 `(14.445,-60,10.445)` 로 이동했는데 `path.to` 는 `[11,-60,7]` 그대로다.
`createPath` 가 `null` 을 돌려주어 기존 경로가 유지된 것이다. 우리 엔진의 프레임도
`path` 는 같았다(parity 가 `rng` 만 지목했다). 그런데 우리 `recalc` 은 5 였다 —
**우리 `move_to_entity` 는 `true` 를 반환했다.**

### 4.5 `adjustedTickDelay` 는 항등이다 (가설 폐기)

바닐라 `MeleeAttackGoal.tick()` 오프셋 259-268 에는 보너스 적용 뒤
`ticksUntilNextPathRecalculation = adjustedTickDelay(ticksUntilNextPathRecalculation)` 가 있다.
우리 코드는 이를 "매 틱 갱신 목표라 항등"이라는 주석만 달고 생략했다. 확인했다.

```
Goal.adjustedTickDelay(int):
  requiresUpdateEveryTick() ? tickDelay : reducedTickDelay(tickDelay)
Goal.reducedTickDelay(int):
  Mth.positiveCeilDiv(tickDelay, 2)
```

`MeleeAttackGoal.requiresUpdateEveryTick()` = `true` 이므로 **항등이 맞다.** 생략은 정당하다.
(`reducedTickDelay` 가 항등이 아닌 경우는 `LeapAtTargetGoal.canUse()` 의
`nextInt(reducedTickDelay(5))` = `nextInt(3)` 과 `RandomStrollGoal.canUse()` 에서만 쓰인다.)

### 4.6 근본 원인

바닐라에는 `moveTo` 가 두 형태 있다.

```java
// PathNavigation (기저)
public boolean moveTo(Entity entity, double speed) {
    return this.moveTo(entity, 1, speed);
}
public boolean moveTo(Entity entity, int regionOffset, double speed) {
    Path path = this.createPath(entity, regionOffset);
    if (path != null && this.moveTo(path, speed)) return true;
    else return false;                                  // 경로 없음 → false, 현재 경로 유지
}
```

`WallClimberNavigation` 은 **2인자 형태만** 재정의한다.

```java
// WallClimberNavigation
public boolean moveTo(Entity entity, double speed) {
    Path path = this.createPath(entity, 0);             // reach 0
    if (path != null) return this.moveTo(path, speed);
    this.pathToPosition = entity.blockPosition();
    this.speedModifier = speed;
    return true;                                        // 경로 없음 → true (직접 기어오름)
}
public Path createPath(Entity entity, int regionOffset) {
    this.pathToPosition = entity.blockPosition();       // 항상 설정
    return super.createPath(entity, regionOffset);
}
```

`MeleeAttackGoal.tick()` 은 오프셋 229-256 에서 **3인자** 형태를 호출한다
(`invokevirtual #216 // Method PathNavigation.moveTo:(Lnet/minecraft/world/entity/Entity;ID)Z`,
`iconst_0` = regionOffset 0). `WallClimberNavigation` 은 이걸 재정의하지 않으므로
**거미의 근접 목표는 벽 타는 폴백을 타지 않고, 경로가 없으면 `false` 다.**

우리 `nav.rs` 의 `move_to_entity_here` 는 `reach` 와 무관하게 벽 타는 폴백을 적용했다.

```rust
let reach = if climber && reach == 1 { 0 } else { reach };
...
if path.is_none() && t.mob_ref().nav.kind == NavKind::WallClimber {
    nav.path_to_position = Some(block);
    nav.speed_modifier = speed;
    return true;                                        // <- 3인자 형태에서도 true
}
```

거미는 `WallClimberNavigation` 을 쓴다(`Spider.createNavigation` 이
`new WallClimberNavigation(this, level)` 을 반환한다 — `javap-spider.txt:112-115`).
`MeleeAttackGoal` 만이 `reach = 0` 으로 호출하므로(`mob/goals/running.rs:465`),
**이 결함은 벽 타는 몹의 근접 목표에서만 나타난다.**

## 5. 수정

`crates/soulshale-game/src/mob/nav.rs`.

1. 벽 타는 폴백을 **2인자 형태(`reach == 1`)에만** 적용한다. 3인자 형태는 기저
   `PathNavigation.moveTo(entity, regionOffset, speed)` 이므로 경로가 없으면 현재 경로를
   그대로 두고 `false` 를 반환한다.
2. `Want::Move` 에 `keeps_path: bool` 을 추가했다. 병렬 경로 탐색의 지연 전달
   (`take_moved_path`)에서 "경로 없음"의 두 의미가 다르기 때문이다.
   - `PathNavigation.moveTo(entity, reachRange, speed)`: 경로 없음 → **현재 경로 유지**, `false`.
   - `PathNavigation.moveTo(x, y, z, speed)` = `moveTo(createPath(...), speed)`:
     경로 없음 → `moveTo(null, speed)` → **`this.path = null`**, `false`.

   이전에는 엔티티 대상 `moveTo` 도 지연 전달에서 `set_moved_path(t, None, speed)` 로 경로를
   지웠다. 이건 모든 몹에 대한 지연 분기 결함이었고, 이번에 함께 맞췄다.
   `move_to_pos` 는 `keeps_path: false` 로 그대로다.

`create_path_to_here` 는 이미 벽 타는 경우 `path_to_position` 을 설정한다
(`nav.rs:913-915`) — 바닐라 `WallClimberNavigation.createPath` 와 일치하므로 손대지 않았다.

## 6. 검증

| 항목 | 결과 |
| --- | --- |
| `spider_rng_after_player_fall` 단독 | `test result: ok. 1 passed; ... finished in 0.51s` |
| `fast_scenarios` 전체(기존 699 + 신규 1 = 700) | `ok. 1 passed; 0 failed; ... finished in 147.53s` |
| `cargo check --workspace --all-targets` | EXIT 0 (기존 경고 `budget.rs:569` dead code 만) |
| `cargo clippy -p soulshale-game --all-targets --no-deps` | EXIT 0, 오류 0 (경고 1227건은 전부 기존 pedantic 린트) |

### 6.1 변이 시험

`let climbs = climber && two_arg;` 를 `let climbs = climber;` 로 되돌려 폴백 범위를 원래대로
만들고 다시 빌드·실행했다.

```
spider_rng_after_player_fall: differs from the golden
  tick 74 m0 (minecraft:spider): rng 206946701130490, expected 231020466371915
test result: FAILED. 0 passed; 1 failed; ... finished in 0.57s
```

**동일한 디버전스가 같은 틱·같은 값으로 재현된다.** 수정이 이 결함의 원인임을 확인했다.
이후 수정을 복원했다.

### 6.2 기존 시나리오가 이 결함을 못 잡은 이유

거미·동굴 거미·좀벌레 시나리오는 8개 있다(`mob_spider_climb`, `mob_spider_jockey_ai`,
`mob_spider_jockey_noai_boat`, `mob_spider_wind_charge_no_anger`, `mob_cave_spider_chase`,
`mob_silverfish_chase`, `fuzz_spider_spawn_level_random`, `mob_ride_attachments`) — 전부 통과한다.
이 디버전스는 **벽 타는 몹 + 실행 중인 `MeleeAttackGoal` + `moveTo(entity, 0, speed)` 의 경로
탐색 실패 + 재계산 카운트가 0 에 도달**이 동시에 필요하고, 기존 시나리오는 이 조합을 만들지
않았다. (각 시나리오의 실제 조건을 하나씩 확인한 것은 아니다 — 조합에 대한 추론이다.)

## 7. 실패한 실험·정정

| 가설 | 결과 |
| --- | --- |
| `tick_selector` 의 `tick_running(force = true)` 가 바닐라와 다르다 | **틀림.** 바닐라 `GoalSelector.tick()` 도 끝에서 `tickRunningGoals(true)` 를 호출한다 |
| `adjustedTickDelay` 생략이 결함이다 | **틀림.** `requiresUpdateEveryTick()` 이 참이라 항등이다 |
| `melee_tick` 재계산이 `nextFloat` + `nextInt` 2회를 뽑는다 | **틀림.** `dist2 >= 1.0` 에서 단락되어 `nextInt(7)` 1회다 |
| 틱 69 의 첫 난수가 근접 목표에서 나온다 | **틀림.** `base_tick` 의 주변 소리 난수 `nextInt(1000)` 이다 |
| 패킷 디코더의 무한정 할당 취약점(32 GiB) | **틀림.** 시험 생성기 `Rng::varint` 의 `i32` 산술 시프트 버그였다 |
| `MELEE n` ↔ 틱 매핑(n=34↔틱 69) | **불확실.** 이전 세션의 매핑은 난수 상태 대조와 어긋났다. 최종 결론은 틱 경계 계측으로만 냈다 |
| `parity_fuzz --replay` 로 최소 재현을 얻는다 | 축소를 다시 시작해 40라운드까지 간다. `task_stop` 으로 취소하고 저장소 시나리오 + parity 러너(0.5 s)로 전환했다 |

`parity_fuzz` 재실행은 `target/parity-fuzz` 를 지우므로 축소 산출물을 먼저
`Copy-Item -Recurse` 로 백업해야 한다.

## 8. 남은 문제

- **병렬 경로 탐색의 `Found::Queued => return true`** — `MeleeAttackGoal` 의
  `moveTo(entity, 0, speed)` 는 바닐라에서 동기적이다. 우리 엔진이 탐색을 큐에 넣으면
  `true` 를 돌려주어 `recalc += 15` 를 놓친다. `performance.mobs.parallel-pathfinding` 이 켜진
  경우에만 닿는 경로이고, 이번 수정으로 다루지 않았다. `keeps_path` 는 이 분기에서도
  맞췄지만 반환값은 여전히 다르다.
- **`nav.rs:644` 의 `clippy::single_match_else`** — `take_moved_path` 의 `match &path`.
  내 수정 이전에도 같은 구조였으므로 기존 경고로 본다. 고치지 않았다.
- **`MeleeAttackGoal.canUse()` 의 20틱 쿨다운**(`COOLDOWN_BETWEEN_CAN_USE_CHECKS = 20`,
  `lastCanUseCheck`)과 `createPath` 호출을 우리 엔진이 구현했는지 확인하지 않았다.
  근접 목표가 실행 중이 아닐 때만 평가되므로 이번 디버전스와는 무관하지만, 별도 확인이 필요하다.
- §3 의 나머지 Critical 항목(참조 서버 분기 커버리지, 프로필별 동작 차이, 실제 클라이언트
  종단 시험, 실제 바닐라 월드/자동 농장/레드스톤 비교, 장시간 상태 추적)은 그대로 미실행이다.
- `cargo clippy -p soulshale-test --all-targets`(의존성 포함)는 제 코드가 아닌
  `soulshale-datapack/src/repository.rs:594` 의 기존 `clippy::as_conversions` 거부 위반에서
  EXIT 101 로 멈춘다. `--no-deps` 로 우회한다. 기존 위반은 고치지 않았다.
