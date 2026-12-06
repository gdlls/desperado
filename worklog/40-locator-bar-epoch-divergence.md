# worklog/40 — 로케이터 바 평가 시점 차이 (parity 실패 원인 분석)

## 1. 목적

`worklog/38` 의 웨이포인트 쌍 갱신은 병렬 파트 CPU 를 플레이어 수에 따라 6.4~13.7 % 줄였고
출력은 비트 단위로 동일했다. 그러나 그 검증은 **기존 웨이포인트 시나리오 2개**
(`locator_bar_mob_waypoints`, `locator_bar_waypoint_icons`)로만 이루어졌고, 두 시나리오는
플레이어가 처음부터 서로 추적 범위 안에 있어서 "추적 패킷과 웨이포인트 패킷의 순서"와
"수신자의 청크 뷰가 갱신된 뒤에 판정하는가"를 한 번도 건드리지 않았다.

그래서 군집·방위각·블록/청크 연결·송신 범위 숨김/표시·팀 변경을 한 번에 덮는 새 시나리오를
만들어 바닐라 골든을 찍고 돌렸다. **parity 가 실패했다.** 이 문서는 그 실패의 원인 분석이다.

## 2. 새 시나리오와 골든

- `crates/soulshale-test/scenarios/locator_bar_crowd_azimuth.json` (2 548 bytes, fast 티어,
  `dimensions`/`client_view`/`client_waypoints`, 40틱, 영역 `[[-16,-61,-16],[431,-58,31]]`)
- 플레이어 6명: steve `x=1.5`, alex `20.5`, bob `100.5`, carol `200.5`, dave `340.5`,
  erin `420.5` (모두 `y=-60`, `z=2.5`), 명령 액션 16개
- 몹 2마리: husk `(420.5, -60, 10.5)`, zombie `(1.5, -60, 10.5)`,
  각각 `waypoint_transmit_range` 1000
- `cargo xtask golden regen locator_bar_crowd_azimuth` → EXIT 0, `goldens: all current`
- 골든: `crates/soulshale-test/goldens/scenarios/locator_bar_crowd_azimuth.json` (66 847 bytes)

## 3. 실패 내용

`parity fast_scenarios` → EXIT 101, `locator_bar_crowd_azimuth FAILED in 7.450 s`.
다른 웨이포인트 시나리오 2개는 통과. 전체 131.79 s. 전체 로그는 `C:\soulshale-target\parity40.log`.

첫 차이는 **틱 6** 이고 총 13줄이다.

| 틱 | 종류 | 내용 |
|---|---|---|
| 6 | missing | `dave waypoint Track ? minecraft:default - pos 360 -60 2` |
| 6 | missing | `steve waypoint Track ? minecraft:default - chunk 21 0` |
| 6 | unexpected | `dave waypoint Track minecraft:player minecraft:default - pos 360 -60 2` |
| 6 | unexpected | `steve waypoint Track ? minecraft:default - pos 340 -60 2` |
| 9 | missing / unexpected | `carol … pos 200 -60 10` — 소스 `?` ↔ `minecraft:zombie` |
| 12 | missing | `steve waypoint Track ? minecraft:default - azimuth -1.571` |
| 15 | unexpected | `steve waypoint Update ? minecraft:default - pos 341 -60 2` |
| 33 | missing / unexpected | `carol … pos 201 -60 10` — 소스 `?` ↔ `minecraft:husk` |
| 34 | missing / unexpected | `alex … pos 60 -60 2` — 소스 `?` ↔ `minecraft:player` |
| 34 | unexpected | `carol waypoint Track ? minecraft:default - pos 40 -60 2` |

## 4. 하네스에서 `?` 의 의미

`client_view.rs:226-245` — 웨이포인트 이벤트 줄은
`waypoint <op> <source> <style> <color> <target>` 이고, `source` 는
**그 클라이언트가 그 UUID 의 `add_entity` 를 이미 받았는가**로 결정된다
(`ClientView::kinds_by_uuid`, `add_entity` 에서만 채워진다). 못 받았으면 `?`.

프레임의 이벤트 목록은 마지막에 정렬되지만(`events.sort()`, `client_view.rs:194`)
`source` 문자열은 **디코딩 시점에 확정**되므로, 같은 틱 안에서
웨이포인트 패킷이 `add_entity` 보다 먼저 처리되면 `?`, 나중이면 타입이 찍힌다.
즉 `?` ↔ 타입 차이는 "아이콘 차이"가 아니라 **패킷 순서 차이**다.

## 5. 바닐라 골든을 직접 디코딩한 결과

골든의 `packets` 는 플레이어별 hex 프레임 목록이다. `ADD_ENTITY = 1`, `WAYPOINT = 141`
(`soulshale-data` 생성 테이블). 틱 6 의 dave 는 **웨이포인트가 먼저, `add_entity` 가 나중**이다.

```
tick  6  steve  waypoint Track src=…0005 (dave)  target=chunk 21 0
tick  6  steve  waypoint Track src=…0006 (erin)  target=chunk 26 0
tick  6  steve  waypoint Track src=…0018 (husk)  target=chunk 26 0
tick  6  alex   waypoint Track src=…0001 (steve) target=chunk 22 0
tick  6  bob    waypoint Track src=…0001        target=chunk 22 0
tick  6  carol  waypoint Track src=…0001        target=chunk 22 0
tick  6  dave   waypoint Track src=…0001        target=pos 360 -60 2
tick  6  dave   add_entity eid=1 uuid=…0001 type=159
tick  6  erin   waypoint Track src=…0001        target=chunk 22 0
```

**같은 쌍이 비대칭이다.** dave(340.5, 청크 21)가 보는 steve(360.5, 청크 22)는 `pos`(블록),
steve 가 보는 dave 는 `chunk 21 0`(청크). 거리는 양쪽 모두 20 블록으로 같다.
차이는 오직 **수신자의 청크 뷰**다. steve 만 막 순간이동했으니 steve 의 뷰만 낡은 것이다.

틱 12 에서도 같다. `tp steve 1.5` 뒤에 steve 는 dave 에 대해 `azimuth` 로 **다시 만든다**
(바닐라). 우리 엔진은 청크 연결이 안 깨진다고 보고 아무것도 보내지 않는다.

틱 15 에서 바닐라는 **아무것도 보내지 않는다**. dave 가 340.5 → 341.5 로 1블록 움직였지만
바닐라의 steve↔dave 연결은 청크(21,0)이고 청크가 그대로라 갱신할 것이 없다.
우리는 블록 연결이라 `Update pos 341 -60 2` 를 보낸다. 틱 6 의 연결 종류 차이가 여기로 이어진다.

틱 34 에서 바닐라의 carol 은 alex 에 대해 **아무 패킷도 받지 않는다**. carol 이 201.5 → 60.5 로
이동했지만, 바닐라의 carol 청크 뷰는 아직 청크 12 중심이라 alex 의 청크 2 를 못 본다.
그래서 기존 청크 연결이 안 깨지고 그대로 유지된다. 우리는 새 뷰(청크 3)로 alex 의 청크 2 를
보므로 청크 연결이 깨지고 블록으로 다시 만들어 `Track pos 40 -60 2` 를 보낸다.

### 뷰 반경은 2청크

골든의 틱 1·3·6·34 에서 `isInViewDistance` 가 참/거짓이 되는 경계로 반경을 좁히면:

- 틱 3: steve(청크 0)가 alex(청크 2)를 **본다** → 반경 ≥ 2
- 틱 34: steve(청크 0)가 carol(청크 3)를 **못 본다** → 반경 ≤ 2
- 틱 6: erin(청크 26)이 steve(청크 22)를 **못 본다** → 반경 ≤ 3
- 틱 1: bob(청크 6)이 alex(청크 1)를 **못 본다** → 반경 ≤ 4

따라서 이 시나리오의 뷰 반경은 **2청크**다.

## 6. 바닐라 바이트코드 근거 (1차 출처)

Mojang `server-26.3.jar` 를 `javap -p -c` 로 직접 읽었다.

1. **연결 종류 판정** — `WaypointTransmitter.isChunkVisible(ChunkPos, ServerPlayer)` 는
   `player.getChunkTrackingView().isInViewDistance(x, z)` 이다. 기하학적 판정이고,
   "청크를 보냈는가"가 아니다.

2. **뷰는 캐시된 필드** — `ServerPlayer.getChunkTrackingView()` 는
   `chunkTrackingView` 필드를 그대로 돌려준다. `setChunkTrackingView` 를 호출하는 곳은
   `ChunkMap.applyChunkTrackingView` 뿐이고, 그 유일한 호출자가 `ChunkMap.updateChunkTracking` 이다.

3. **`updateChunkTracking` 의 시점** — `ChunkMap.tick()`(protected) 이 모든 플레이어에 대해
   `updateChunkTracking` 을 부르고, 이어서 엔티티 추적을 한다.
   `ServerChunkCache.tick(BooleanSupplier, boolean)` 이 이를 부른다.

4. **`ServerLevel.tick` 순서** — `world border` → `weather` → `tickPending`
   (blockTicks / fluidTicks / raid) → **`chunkSource`** (`getChunkSource().tick(hasTimeLeft, true)`)
   → `blockEvents` → `entities` (`entityTickList.forEach`) → `blockEntities` →
   `entityManagement` → `debugSynchronizers`.

5. **`MinecraftServer.tickChildren` 순서** — `getPlayerList().getPlayers().forEach(connection.suspendFlushing)`
   → `commandFunctions` → `clocks` → **`levels`** (각 `ServerLevel.tick`) → `connection`
   (`tickConnection`) → `players` (`PlayerList.tick()`) → `debugSubscribers` → `gameTests` →
   `server gui refresh` → `tickables`.

6. **결정적: 웨이포인트 갱신은 틱 페이즈가 아니라 위치 설정자 안에 있다.**
   `Entity` 안의 유일한 `updateWaypoint` 호출은 틱 메서드가 아니라
   `blockPosition` / `inBlockState = null` / `chunkPosition` 을 갱신하고
   `levelCallback.onMove()` 를 부르는 **위치 설정자** 안에 있다. 그 끝에서
   `!firstTick` 이고 레벨이 `ServerLevel` 이고 `!isRemoved()` 일 때
   `WaypointTransmitter` 면 `ServerWaypointManager.updateWaypoint(this)`,
   `ServerPlayer` 면 `updatePlayer(this)` 를 부른다.
   `LivingEntity.onAttributeUpdated` 는 `trackWaypoint` / `untrackWaypoint` 를 부른다.

즉 바닐라의 로케이터 바는 **엔티티가 움직이는 그 순간**에 평가되고,
그 시점의 `chunkTrackingView` 를 쓴다. 명령 텔레포트는 `chunkSource.tick` **이전**에
실행되므로 **이전 틱의 뷰**로 판정하고, 웨이포인트 패킷이 추적 패킷보다 먼저 나간다.
엔티티 틱 안의 이동은 `chunkSource.tick` 이후이므로 **이번 틱의 뷰**로 판정한다.

## 7. 우리 엔진과의 차이

우리 엔진은 `world.rs` 의 페이즈 순서가 `Chunks → Tracking → ChunkSending → PlayerTicks → NetworkOut`
이고, `waypoints.tick` 은 `tick_connections` 안(`PlayerTicks`, 즉 추적 **이후**)에 있다.
`Snapshot::view` 는 `player.connection.chunks.view()` 를 그 자리에서 읽는다.

- 명령 텔레포트(추적 이전 이동): 바닐라는 이전 틱 뷰, 우리는 이번 틱 뷰 → **연결 종류가 갈린다**
- 명령 텔레포트의 웨이포인트 패킷: 바닐라는 추적 패킷보다 먼저, 우리는 나중 → **`?` ↔ 타입이 갈린다**
- 틱 12·15·34 의 차이는 전부 틱 6 에서 갈라진 연결 종류의 파생이다

## 8. worklog/38 회귀가 아니다

`git show a3552dd2:crates/soulshale-server/src/waypoints.rs` (worklog/38 이전) 를 읽었다.

- `connect()`: `ignores` → `None`, `distance > REALLY_FAR` → `Azimuth`,
  `!receiver.sees_chunk(source.chunk)` → `Chunk`, 그 외 `Block`. **현재와 같다.**
- `broken()` 의 청크 분기: `chessboard(last, source.chunk) > 1 || ignores || receiver.sees_chunk(last)`
  이고 `last` 는 직전 틱 청크다. `prev_chunk` 열을 도입한 현재 코드와 **같은 판정**이다.

`prev_chunk` 수정이 바꾸는 것은 "청크가 정확히 1칸 움직였을 때"뿐이고 이 시나리오에는 그 경우가 없다.
따라서 이 divergence 는 worklog/38 이 만든 것이 아니라, 기존 시나리오 2개가 한 번도 덮지 못한
**기존부터 있던 구조적 차이**다.

## 9. 처리

`crates/soulshale-test/scenarios/divergences/locator_bar_crowd_azimuth.toml` 에 틱 6 을 기록한다.
러너 규칙(`runner.rs:404`)상 첫 divergence 틱이 기록된 틱과 같으면 통과하고,
고쳐지면 "matches the golden now: remove …", 일부만 고쳐지면 "the first divergence moved …" 로
보고된다. 즉 이 시나리오는 **추적되는 알려진 차이**가 된다.

**대가:** divergence 를 기록하면 틱 6 이후는 검사되지 않는다. 이 시나리오가 의도한
군집·방위각·송신 범위·팀 변경 커버리지 중 틱 6 이후 부분(틱 12 방위각 재작성, 틱 15 청크 무갱신,
틱 21/26 송신 범위 숨김·표시, 틱 33/34, 틱 36 팀, 틱 38 색상)은 이 문서와 골든에만 남는다.

## 10. 고치려면

바닐라는 한 틱에 평가 시점이 둘이다.

- **시점 A** (`ChunkMap.tick` 이전, 명령 텔레포트): 모든 수신자가 **이전 틱 뷰**
- **시점 B** (`ChunkMap.tick` 이후, 엔티티 틱 이동): 모든 수신자가 **이번 틱 뷰**

한 쌍은 소스나 수신자가 시점 A 에서 움직였으면 시점 A 에서, 시점 B 에서 움직였으면 시점 B 에서
평가된다. 우리 엔진의 단일 스윕은 시점 B 의 뷰만 쓴다.

설계 방향:

1. 추적 패스 **이전**에 플레이어별 `ChunkView` 를 스냅샷한다.
2. 추적 패스 이전에 위치가 바뀐 엔티티를 표시한다(명령 텔레포트).
3. `pair()` 와 `isBroken` 판정에서, 그 쌍의 계기가 시점 A 였으면 스냅샷 뷰를 쓴다.
4. 시점 A 의 웨이포인트 패킷이 추적 패킷보다 먼저 나가도록 순서를 맞춘다.

비용과 위험:

- `worklog/38` 이 측정·최적화한 바로 그 핫패스다. `Snapshot` 에 뷰가 둘 필요성이 생긴다.
- `Snapshot::changed` 가 `view` 를 포함하는데, 바닐라는 **뷰 변화만으로는 로케이터 바를
  갱신하지 않는다**(위치 변화·속성·팀만 계기). 이 항을 어떻게 다룰지가 설계를 좌우한다.
- 검증은 parity 697 시나리오(직렬+병렬)와 `part_nanos` ABBA 재측정을 모두 다시 해야 한다.
- 2회 스윕으로 나누면 최악의 경우 비용이 늘어난다. "시점 A 에 움직임이 없으면 건너뛰기"가 필수다.

## 11. 남은 문제

- **시점 A 를 아직 구현하지 않았다.** divergence 로 기록만 했다.
- `scale_bench` 는 모든 플레이어가 동일하게 움직여서 방위각 패킷이 한 번도 나가지 않는다.
  이 시나리오가 방위각을 실제로 덮는 첫 케이스다.
- 이 divergence 가 **명령 텔레포트에만** 걸리는지, 엔티티 틱 이동에도 걸리는지는
  바닐라 골든으로 확인하지 못했다. `PlayerList.tick()` 이 레벨 틱 **이후**에 있고
  클라이언트 이동 적용 지점을 특정하지 못했다.
- 틱 6 이후 커버리지가 사라졌다. 시점 A 를 고친 뒤 divergence 파일을 지우면 돌아온다.
- `worklog/38` §6.4 의 `compute.parts` 벽 시간 수치는 여전히 신뢰 불가(3배 어긋남, 미해명).
