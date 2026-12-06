# 34. 감사 2건과 이슈 #8 의 정량 측정

목표 §2(전수 감사)·§7(핫패스)·§9(보안·안정성)·§3(엣지 케이스 검증)의 남은 격차를 채우기 위해
읽기 전용 감사 2건을 돌리고, 상류 이슈 #8(엔드 엔더맨 무리 크기)을 양쪽 정량 측정으로 좁혔다.
이번 세션에서 **엔진의 게임 동작을 바꾼 것은 없다.** 계측(`#[cfg(test)]`)과 문서만 추가했다.

## 1. 목적

검증자가 지적한 격차 중 네 가지가 이번 작업의 대상이다.

- §2 감사 문서 없음 → 감사 A·B 로 채운다.
- §7 핫스팟 일부만 → 감사 A 가 "월드 크기에 비례하는 틱 경로"의 전체 목록을 준다.
- §9 퍼징·동시성 검증·장애 주입 없음 → 감사 B 가 재현 후보를 준다.
- §3 실제 분포 미측정 → 이슈 #8 의 무리 크기 분포를 우리 엔진에서 실제로 잰다.

## 2. 감사 A — 월드 크기에 비례하는 틱 경로

읽기 전용 전수 스캔. "틱 경로에서 월드 크기(플레이어 수·몹 수·청크 수)에 비례하는 순회"를
찾았다. **A-1 만 확정된 구조적 병목이고, 나머지는 목록이다.**

### 2.1 A-1 (최우선) — 매 틱 전체 몹 스캔

`crates/soulshale-game/src/mob/spawn/natural.rs:203` — `create_state` 가
`level.entities.all_mobs()` 로 **매 틱** 자연 생성 상태를 만든다. 경로는
`world.rs:1089` → `mobs.rs:593/591` → `spawn::tick` → `tick_world`/`tick_tiled` → `create_state`.

`performance.spawning.monster-interval` 기본값이 1 이라 몹 카테고리가 매 틱 due 다. 스캔 안에서
몹마다 `counts_for_caps` → `store.get` → `Category::of` → `is_loaded_full` → `spawn_cost` →
`state.counts` 갱신 → `mob_chunks` 해시 갱신을 한다.

`spawn_cost` 는 테이블에 비용이 없을 때(`spawn_costs = {}`)도 몹마다 호출된다. 엔드·오버월드
대부분의 바이옴은 비용이 비어 있으므로, 이 호출은 **대부분의 몹에서 아무 일도 하지 않고
해시 조회만 한다.**

### 2.2 A-2 — 매 틱 `all_players()` 전체 스캔 20여 곳

`survival/sleep.rs:69,595`, `presence.rs:106`, `player/using.rs:426`,
`soulshale-server/src/mobs.rs:573,669,771,1226`, `world.rs:423,449(틱당 2회),1254,1392`,
`players.rs:257,263,269(FanOut 3회),649,662`, `survival.rs:611,766`, `spectator.rs:101`,
`progress.rs:288,299`, `waypoints.rs:1019`, `world_updates.rs:156`.

가장 비싼 후보는 `waypoints.rs:1019` — `Vec::with_capacity` + 플레이어마다 `Snapshot` 을 만든다.

### 2.3 A-3 — 티커 × 플레이어 곱 구조

- `block/spawner.rs:310` `has_nearby_alive_player` — 스포너 1개당 O(플레이어), 매 틱.
- `block/creaking_heart.rs:507` `nearest_player_near`.
- `mob/boss/wither/bar.rs:62`, `mob/boss/dragon/phase.rs:355`.

### 2.4 A-4

- `world_updates.rs:69` — 플레이어 × 변경 청크.
- `world_updates.rs:127` — 블록 엔티티 업데이트 1건 × 플레이어 전체.

### 2.5 A-5 — 매 틱 플레이어 수 비례의 새 `Vec`

`sleep.rs:595`, `mobs.rs:573,669`, `players.rs:263,662`, `spectator.rs:101`,
`progress.rs:288,299`, `waypoints.rs:1018`.

### 2.6 B (조건부) — 이벤트·저주기 경로

수면 충족 시 `sleep.rs:656,662`; 스포너당 20틱 `trial_spawner.rs:674`; 20틱
`raid/snapshot.rs:58`, `dragon/fight.rs:479`; 1200틱 `guardian.rs:756`; `phantom.rs:639`;
**블록 변경 이벤트마다 전체 몹 스캔** `mob/nav.rs:1097` `block_shape_changed`;
`mob/common.rs:360`, `mob/animal.rs:404`, `block/fire.rs:337`, `block/portal.rs:132`(인덱스
조기 반환, 폴백만 전수), `sculk_shrieker.rs:207,269`, `warden.rs:444`, `dragon/fight.rs:654`,
`survival/deliver.rs:29,481,504`, `survival.rs:531`, `world_updates.rs:336,365,445`,
`blocklog/mod.rs:358`, `session_recording.rs:488,708`, `mobs.rs:718`, `spear.rs:1066`,
`trident.rs:311`, `paper_extra.rs:330`, `decoration/hanging.rs:860`,
`level/particles.rs:114`, `mob/spawn.rs:1206`.

### 2.7 C (애매) / D (이미 대체됨)

C: `dragon/fight.rs:531`, `mob/animal.rs:459,404`, `dragon/phase.rs:355`,
`soulshale-server/src/world.rs:907`.

D — 이미 인덱스로 대체되어 있어 **손대지 않는다**:

- `entity/store.rs:673 for_each_in` / `:711 for_each_in_subset` — 호출부 200여 개를 검토한 결과
  **월드 전체 AABB 가 없다.** 전부 지름 8~64 블록이다.
- `mob/activation.rs` `NearbyPlayers`, `mob/nearby.rs` 청크별 플레이어 인덱스.
- `survival/deliver.rs:24 build_grid`, `players.rs:269 slot_of`, `block/portal.rs:129`.
- `chunks/holders.rs:353 for_each_full` 은 **플러그인 API 전용**이며 틱 경로가 아니다. 틱 경로의
  청크 순회는 `Chunks::random_ticking_chunks` 뿐이고, 로드된 청크 맵 전체 스캔은 없다.

## 3. 감사 B — 신뢰할 수 없는 입력·자원 고갈·크래시 경로

### 3.1 요약

클라이언트 입력 경로는 이미 매우 체계적으로 제한되어 있다. **클라이언트 패킷에서 "무제한"으로
도달하는 경로는 확인되지 않았다.** 남은 항목은 운영자·플러그인 배포 경로(A), 미측정 락 경합(B),
현재 도달 불가한 복제 후보(C), 상한은 있으나 과도한 예산(D)이다.

### 3.2 A (확정) — 데이터팩 파일당 크기 상한 없음

`crates/soulshale-datapack/src/loader.rs:257` — 데이터팩 JSON 파일당 크기 상한이 없다
(`read_to_string`). `compact_json`(`:279`) + `RawValue::from_string` 때문에 파일 1개당 3~4배
메모리를 쓴다. 폴더 팩은 바이트 상한이 **전무**하다 — `repository.rs:49` 의
`MAX_EXTRACTED = 1 GiB` 은 zip 팩에만 적용되고, 폴더 팩은 파일 수만 센다
(`repository.rs:539-547`). `loader.rs:540` 의 태그 목록 로딩도 같은 패턴이다.

### 3.3 B (락 경합, 교착 아님, **미측정**)

`soulshale-net/src/limits.rs:158-179` `evict_for` + `lib.rs:744` — `ConnectionLimiter::admit` 가
tokio 워커에서 **동기 `Mutex` 를 잡은 채 큐 전체를 순회**한다. 큐 길이는 `max_pending * 2` 이고
`max-pending-connections` 의 최대는 **100 000**(`catalogue.rs:404-405`)이므로 최악 200 001회
순회다. `limits.rs:459-464` 의 `Slot::drop` 도 같은 전역 뮤텍스를 쓴다.

### 3.4 C (복제/소실 후보, **현재 도달 불가**)

`crates/soulshale-game/src/block/container.rs:1277` —
`c.insert("Slot", i8::try_from(i).unwrap_or(0))`. 바닐라는 부호 없는 바이트인데 여기서는 `i8`
이므로 슬롯 128 이상은 0 으로 기록되고, 읽기 쪽 `slot & 255`(`:1304`)로 복원된다. 저장→로드
사이클에서 슬롯 128 이상 스택이 슬롯 0 으로 붕괴한다. 현재 최대 컨테이너가 27슬롯이라 도달
불가이며, 플러그인 API 로 128슬롯 이상 컨테이너가 추가되면 조용히 손실된다.

**지금 고치지 않는다.** 도달 불가이고, 고치면 상류와 갈라진다. §9 체크리스트에 "바닐라 unsigned
byte 로 맞춤"으로 남긴다.

### 3.5 D (상한은 있으나 과도)

- `soulshale-net/src/limits.rs:525-538` `ByteBudget::new` + `conn.rs:299-302` — 버스트가
  `rate*8 + largest` 이고 `largest = MAX_UNCOMPRESSED = 8 MiB` 다. 기본
  `max_inbound_bytes_per_second = 1 MiB` 이므로 연결당 즉시 16 MiB. `max_connections = 1024` 를
  곱하면 **전역 상한 없이 약 16 GiB** 가 된다.
- `catalogue.rs:399-400` `max-inbound-packets` 상한 1 000 000.
- `soulshale-storage/src/compression.rs:7,205-237` `MAX_DECOMPRESSED = 100 MiB`, 스레드 로컬
  scratch 가 100 MiB 까지 자란다.

### 3.6 E (애매) / F (이미 방어됨)

E: `compression.rs:205-237`(플레이어 경로 아님), `conn.rs:629-645`(버스트 8 MiB),
`plugin-host/src/events/bus.rs:473-510`(`CallCtx::reborrow` 락 전수 확인 못 함),
`datapack/src/vanilla.rs:266-274`(SHA-1 고정 검증으로 방어됨).

F — 이미 방어되어 있어 **손대지 않는다**: `protocol/src/frame.rs:15,251-257,291-297`,
`compress.rs:6,100-113`(해제 출력 = 선언 크기 1회 할당), `codec.rs:160-174` `len_prefix`,
`components_nbt.rs:1037-1039` `MAX_ELEMENTS = 1<<16`,
`nbt/src/read.rs:10-16,386-397`(네트워크 2 MiB / 파일 100 MiB / 깊이 512, 명시적 힙 스택),
`snbt.rs:13-26`, `net/src/limits.rs:42-51,249-312`, `config.rs:203-212`, `auth.rs:73-86`,
`net/src/outbound.rs:71,120,174-198`, `storage/src/compression.rs:116-127,239-248,294-337`,
`world/src/chunks/mod.rs:3101,3353` `save.max_backlog`,
`plugin-host/src/packets.rs:34,122,381-391`(`MAX_LISTENERS = 4096`,
`MAX_PENDING_PER_PLAYER = 2048`, `MAX_BODY`), `events/bus.rs:27` `MAX_CUSTOM = 1<<16`,
`serial_lock.rs:88-102` `closes_cycle`, `bedrock/src/raknet.rs:100-112`(4 MiB / 8192 / 8 /
8 MiB / 2000), `nethernet.rs:46-72`, `session/limit.rs:16`, `command/src/limits.rs:28-41`,
`snbt_error.rs:13` `MAX_STEPS = 1<<20`, `protocol/src/chat.rs:9-21`.

**프로토콜·네트워크·플러그인호스트 크레이트의 프로덕션 코드에는 `unwrap()`/`expect()`/`panic!`
이 0건이다.**

### 3.7 권장 다음 단계

1. B 항을 §9 장애 주입으로 재현 검증한다.
2. C 항 `Slot` 인코딩을 바닐라 unsigned byte 로 정정한다(1줄). 도달 가능해질 때.
3. D 항 전역 인바운드 메모리 예산 도입 여부를 결정한다.
4. A 항 데이터팩 파일당 바이트 상한을 도입한다.

## 4. 이슈 #8 — 엔드 엔더맨 무리 크기의 정량 측정

`worklog/33` §7 에서 구조적 차이가 없음을 바닐라 바이트코드와 바닐라 팩 JSON 으로 확인했다.
이번 세션은 **우리 엔진의 실제 분포**를 잰다.

### 4.1 이전 측정이 무효였던 이유

`worklog/33` 시점의 측정(`packsizes2.log`)은 표본이 무효였다.

```
pack attempts:  106063
inner iterations 132740 (reached the spawn list 132740, picked an entry 42)
rejections: distance 42887 / no entry 89722 / ...
```

원인은 두 가지였다.

1. **테스트가 7개 카테고리를 전부 due 로 돌렸다.** 엔드의 스폰 목록은 몬스터에만 엔더맨이 있고
   나머지 6개 카테고리는 비어 있으므로, 6/7 의 무리가 항목을 고르기 전에 `break` 했다. 실제로
   항목을 고른 무리는 42개뿐이었다.
2. **`reached` 카운터가 거리 검사 이전에 증가**하고 있었다. 라벨("스폰 목록에 도달")과 실제
   위치가 달랐다.

또한 **몬스터 캡(70)이 금방 차서** 몬스터 카테고리가 대부분 중단됐다. 600틱 동안 세계에 남은
몹은 71마리였다.

### 4.2 수정

- `reached` 를 `right_distance` **이후**로 옮겼다.
- 측정 테스트를 몬스터 카테고리만 due 로 돌린다.
- 매 라운드 끝에 그 라운드가 넣은 몹을 모두 꺼내서, 캡이 차서 라운드가 끊기지 않고 매 라운드가
  빈 세계에서 시작한다. **이것은 표본 추출 장치이지 무리의 동작을 바꾸지 않는다.** 한 라운드
  안의 밀도는 실제 캡이 허용하는 수준으로 유지된다.
- `isValidSpawnPostitionForType` 를 블록 / 스폰 규칙 / 박스로 분해하고,
  `Monster.isDarkEnoughToSpawn` 의 `sky > nextInt(32)` 롤을 따로 센다.
- 무리 단위를 세 가지로 나눈다. 바닐라의 `totalSpawned` 는 **3회 루프 밖**에서 0 으로
  초기화되므로(`javap` offsets 48-52, `spawnCategoryForChunk` 은 `spawnCategoryForPosition` 을
  **한 번만** 호출하고 3회 루프는 그 안에 있다) 2·3번째 패스는 클러스터 상한에 잘린다. 따라서
  "온전한 무리"는 **첫 패스 중 항목을 고른 것**이다.

### 4.3 광량 규칙 — 직접 검증 (새 회귀 테스트)

`the_end_light_roll_rejects_fifteen_of_32` (`mob/spawn/tests.rs`). 합성 평면 세계의 지표면 위
`(8, -60, 8)` 에서 `level.light()` 가 `(15, 0)` 임을 확인하고, `LegacyRandom` 로
`is_dark_enough_to_spawn` 을 65 536회 호출한다.

기대값은 `17/32 × 65 536 = 34 816`, 허용 오차는 이항분포의 4σ = 511. **통과했다.**

즉 엔드의 하늘빛 15 에서는 `sky > nextInt(32)` 이 정확히 15/32 = 46.875 % 를 거부한다. nominal
무리 크기 4 는 따라서 **Binomial(4, 17/32)** 이다: 0 → 4.83 %, 1 → 21.89 %, 2 → 37.21 %,
3 → 28.11 %, 4 → 7.97 %. **최빈값은 2, 그다음 3** 이다.

### 4.4 무리 크기 분포 — 실측

`cargo test -p soulshale-game --lib -- --ignored the_end_pack_sizes --nocapture`
(600라운드, 합성 평면 세계, 몬스터 카테고리만, 라운드마다 몹 제거)

```
chunk attempts: 5851          (= spawnCategoryForPosition 호출)
pack attempts:  14269         (3회 패스)
inner iterations 46412 (passed the distance test 37920, picked an entry 11856)
whole groups: 5005 of 5851 first passes

  n   all passes   first pass   whole group   Binomial(4, 17/32)   one position call
  0       23.61 %       20.65 %         7.23 %                  4.83 %               10.31 %
  1       32.91 %       22.08 %        25.81 %                 21.89 %                2.53 %
  2       28.41 %       30.18 %        35.28 %                 37.21 %                4.61 %
  3       12.74 %       21.94 %        25.65 %                 28.11 %                7.21 %
  4        2.33 %        5.14 %         6.01 %                  7.97 %               75.34 %

packs by the max they ended with: [0, 696, 611, 570, 12392, 0, 0, 0, 0]
rejections: distance 8492 / no entry 0 / invalid type 17929 / energy 0 /
            pre-spawn skip 0 / pre-spawn abort 0 / no behaviour 0 / invalid position 405
pack ended by: group size reached 0 / cluster size reached 4408
isValidSpawnPostitionForType: 37920 calls, turned down by the block 0 / the spawn rules 17929 / the box 0
isDarkEnoughToSpawn: 37920 rolls, 17929 turned down by `sky > nextInt(32)` (47.28 %)
mobs put into the world over the rounds: 19586
```

### 4.5 해석

1. **온전한 무리 5 005개의 최빈값은 2(35.28 %), 그다음 1(25.81 %)과 3(25.65 %)이 거의 동률,
   4 는 6.01 % 다.** Binomial(4, 17/32) 예측(37.21 / 21.89 / 28.11 / 7.97)과 같은 모양이고,
   약간 작은 쪽으로 치우쳐 있다. 이 잔차는 무리 **안에서** 발생하는 거리 거부(전체 반복 46 412 중
   8 492 = 18.3 %)와 `isValidPositionForMob` 거부(405)로 설명된다.

2. **이 측정에서 `isValidSpawnPostitionForType` 가 거부한 17 929건은 전부 광량 롤이다.**
   블록 검사는 0건, 박스 검사는 0건이었다. 즉 이 세계에서 무리 크기를 줄이는 요인은 오직
   `sky > nextInt(32)` 과 거리 검사다.

3. **광량 롤 거부율 47.28 % 는 15/32 = 46.875 % 에서 1.58σ 떨어진 값**이다(기대 17 775,
   관측 17 929, σ = 97.2). 잡음 범위 안이다.

4. **위치 호출 단위로는 75.34 % 가 정확히 4마리를 넣는다.** 3회 패스가 `totalSpawned` 를 공유하고
   클러스터 상한이 4 이므로, 한 자리에서 일어나는 한 번의 스폰 사건은 대부분 4마리다.

5. **reporter 가 Mojang 서버에서 본 "3~2 마리 무리"는 이 알고리즘의 예측과 정확히 일치한다.**
   wiki 의 "groups of four" 는 스폰 항목의 `count` 이지 관측값이 아니다.

### 4.6 남은 것

- **바닐라 참조 측정은 아직 없다.** Mojang `server.jar` 로 서버를 띄우고 실제 클라이언트로
  접속해야 하며, 엔드 스폰은 플레이어가 24~576 블록 안에 있어야 한다. 위 수치는 **우리 엔진의
  분포이지 바닐라와의 비교가 아니다.**
- **합성 평면 세계는 엔드의 지형이 아니다.** 다만 §4.5-2 처럼 이 세계에서 블록 검사가 한 건도
  거부하지 않았으므로, 지형 차이가 무리 크기를 줄이는 방향으로 작용하지는 않았다.
- 실제 엔드 지형에서의 분포는 여전히 미측정이다.

## 5. 검증

| 항목 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | EXIT 0 |
| `soulshale-game --lib` | 581 passed / 0 failed / 12 ignored (64.21 s) |
| `the_end_light_roll_rejects_fifteen_of_32` | 통과 (새 회귀 테스트) |
| `the_end_pack_sizes` (`#[ignore]`) | 통과, 표본 11 856 무리 |

`cargo check` 의 남은 경고는 전부 기존 것이다: `soulshale-proxy` 10건, `xtask/src/roundtrip.rs:655`
`target` 미사용 1건, `soulshale-server/src/budget.rs:569` `memory_limit` 1건(상류 파일이라
고치지 않는다).

**`soulshale-game` 에서 새로 나온 경고는 0건이다.**

## 6. 남은 문제

- 감사 A-1(`natural.rs:203` 매 틱 전체 몹 스캔)의 최적화는 **설계만 하고 구현하지 않았다.**
  후보는 (1) `spawn_cost` 를 테이블에 비용이 없을 때 건너뛰기, (2) `store.get` 간접 제거.
  채택하려면 A/B 측정과 상태 해시 확인이 필수다.
- 감사 B 의 B 항(연결 제한자 락 경합)은 **미측정**이다. §9 장애 주입으로 재현해야 한다.
- 감사 B 의 A 항(데이터팩 파일당 상한 없음)과 D 항(전역 인바운드 메모리 예산)은 **결정만 하고
  구현하지 않았다.**
- `JumpCandidates` 박싱의 goat 롱점프 성능 영향은 여전히 미측정이다.
- 머지 후 +2.45 % 의 원인 미귀속, parity 간헐 실패(17회 중 1회) 미해결.

## 7. 변경 파일

- `crates/soulshale-game/src/mob/spawn/natural.rs` — `pack_probe` 계측(거리 검사 이후 `reached`,
  `first_packs`/`first_picked`/`positions`, `type_*`/`light_*` 카운터, `Position` 가드).
- `crates/soulshale-game/src/mob/spawn/rules.rs` — `valid_position_for_type` 과
  `is_dark_enough_to_spawn` 에 `#[cfg(test)]` 카운터.
- `crates/soulshale-game/src/mob/spawn/tests.rs` — `the_end_light_roll_rejects_fifteen_of_32`
  (새 회귀 테스트), `end_packs` 헬퍼, `the_end_pack_sizes` 재작성.
- `worklog/34-audits-and-end-pack-measurement.md` — 이 문서.

프로덕션 코드 경로는 바뀌지 않았다. 계측은 전부 `#[cfg(test)]` 이다.
