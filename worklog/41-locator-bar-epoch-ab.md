# worklog/41 — 로케이터 바 시점 A/B 구현 (추적 이전 스윕 + 판정 이력)

## 1. 목적

`worklog/40` 은 새 시나리오 `locator_bar_crowd_azimuth` 의 parity 실패(틱 6)를 바닐라
바이트코드(`Mojang server-26.3.jar` 를 `javap -p -c` 로 직접 읽음)로 원인 규명하고
`scenarios/divergences/locator_bar_crowd_azimuth.toml` 로 기록한 문서다. 결론은 두 가지였다.

1. **평가 시점이 다르다.** 바닐라는 쌍을 `Entity` 의 위치 설정자 안에서 판정한다
   (`setPos` → `ServerWaypointManager.updateWaypoint` / `updatePlayer`). 우리 엔진은 틱의
   한 페이즈(엔티티 추적 이후, 플레이어 틱 이후)에서만 판정했다. 명령 텔레포트는
   `ChunkMap.tick()` 이전에 실행되므로 바닐라는 **이전 틱의 청크 추적 뷰**로 판정하고,
   웨이포인트 패킷을 추적 패킷보다 **먼저** 보낸다.
2. **뷰 변화만으로는 판정하지 않는다.** `Snapshot::changed` 가 `view` 를 포함하고 있어서
   뷰만 바뀐 수신자도 전체 판정을 돌았다. 바닐라는 뷰 변화만으로는 로케이터 바를 갱신하지
   않는다.

이 문서는 그 두 가지를 고친 구현과, 그 과정에서 **같은 함수 안에서 발견한 별개의 정확성
결함 2건**(`judged` / `pending`)의 수정, 그리고 검증·변이·성능 측정 결과다.

## 2. 구현

### 2.1 `Snapshot::changed` 에서 뷰 항 제거

`crates/soulshale-server/src/waypoints.rs`. `|| self.view != before.view` 를 지웠다.
바닐라는 쌍을 "소스나 수신자가 움직였거나 속성·팀이 바뀌었을 때"만 판정하고, 뷰가 움직였다고
판정하지 않는다. 주석에 그 근거를 남겼다.

### 2.2 두 스윕 (`pre` / `post`)

`Waypoints::tick` 에 `pre: bool` 을 추가했다.

- `pre = true`: 엔티티 추적 **이전**. `now.view = before.view` 으로 덮어써서 "마지막 추적
  패스의 뷰"로 판정한다. `World::move_player` 가 서버 측 이동에서 청크 뷰를 즉시 갱신하더라도
  바닐라가 판정하는 뷰는 그 갱신된 뷰가 아니다.
- `pre = false`: 기존 위치(플레이어 틱 이후). 이번 틱의 뷰로 판정한다.

호출 지점:

- `crates/soulshale-server/src/world.rs` — `lap!(self, Chunks)` 뒤, `track_entities` 앞.
  `set_waypoint_interval` + `tick_waypoints_before_tracking`.
- `crates/soulshale-server/src/players/connection_tick.rs` — 기존 `tick_connections` 안의
  호출에 `false`, 새 메서드 `tick_waypoints_before_tracking` 에 `true`.

`pre` 스윕이 `self.players` 를 갱신하므로 `post` 스윕은 "pre 이후에 바뀐 것"만 판정한다.
바닐라도 이동 한 번에 판정 한 번이다.

### 2.3 `keeps()` — 건너뛰기는 "판정해도 아무 패킷이 안 나오는가"와 동치여야 한다

자유 함수로 뽑았다. 기존 조건에 **청크 연결의 뷰 항**을 추가했다.

```rust
fn keeps(kind: Kind, source: &Source, receiver: &Snapshot) -> bool {
    kind != Kind::Azimuth
        && (kind == Kind::None) == source.ignores(receiver)
        && (kind != Kind::Chunk || !receiver.sees_chunk(source.prev_chunk))
}
```

`Connection.isBroken` 의 청크 분기는 "수신자가 소스의 **직전 틱** 청크를 보는가"를 묻는다.
이 항이 없으면 뷰가 바뀐 수신자의 청크 연결이 깨지는 것을 놓친다. `receiver()` 의
`moved_only` 루프와 `receiver_fast()` 의 `checked` 경로 둘 다 이 함수를 쓴다.

### 2.4 `judged` — 행별로 "마지막 전체 판정의 뷰"를 기록

`receiver_fast()` 의 **마스크 기반 건너뛰기**는 쌍별 `keeps` 를 적용할 수 없다. 마스크는
"블록/청크 연결을 종류만으로 건너뛴다"이고, 청크 연결의 뷰 항을 보지 못한다. 그래서
`Fast` 가 안전한 조건은 **행의 청크 연결들이 지금과 같은 뷰 아래에서 판정된 적이 있을 때**
뿐이다.

- `Waypoints::judged: Vec<Option<Option<ChunkView>>>` (바깥 `None` = 알 수 없음)
- `Row` 에 `judged: &'a mut Option<Option<ChunkView>>`
- `receiver()`:
  - `before` 가 없는 경로(전체 판정) → `Some(receiver.view)`
  - `judged = row.judged.is_some_and(|v| v == receiver.view)`
  - `judged && (unchanged || moved_only) && covers` 일 때만 `receiver_fast`
  - `unchanged` 부분 판정 → 뷰가 그대로면 유지, 아니면 `None`
  - `moved_only` 루프(전체 판정) → `Some(receiver.view)`

`unchanged` 부분 판정에서 `None` 으로 무효화하는 것은 보수적이다. 뷰가 바뀌었는데
판정하지 않은 쌍은 "이 뷰 아래에서 검증된 적 없는" 상태이기 때문이다.

### 2.5 `pending` — 소스의 청크가 수신자 뷰 안으로 들어온 채로 유지된 연결

`judged` 와 **독립적인** 두 번째 구멍이다. `isBroken` 는 직전 틱 청크와 비교하므로, 소스가
청크를 1칸 옮겨 수신자의 뷰 안으로 들어오면 그 틱에는 연결이 유지되고(직전 청크는 아직
뷰 밖), **다음 판정에서** 깨진다. 뷰가 그대로여도 `judged` 는 통과하므로 마스크가 이 쌍을
건너뛰면 안 된다.

- `Waypoints::pending: Vec<Vec<u64>>` — `kinds` 와 같은 레이아웃의 슬롯 마스크
- `pair()` 진입 시 해당 슬롯 비트를 지운다(판정했으므로)
- 청크 연결이 유지되는 분기에서 `receiver.sees_chunk(source.chunk)` 이면 비트를 세운다
- `receiver_fast()` 에서 `todo |= pending & due`

`due` 는 **판정이 예정된 쌍**만 남긴다. 수신자가 안 움직이고 소스도 안 움직이면 바닐라도
판정하지 않으므로, `pending` 이라고 강제로 판정하면 바닐라가 보내지 않는 패킷을 보내게 된다.

```rust
let due = if unchanged { fast.changed[word] | fast.slow_changed[word] } else { !0 };
```

`forget()` 은 다른 모든 행에서 그 슬롯의 비트를 지우고 자기 행을 초기화한다.

## 3. 새 시나리오와 골든

`crates/soulshale-test/scenarios/locator_bar_chunk_into_view.json` (fast 티어, 12틱).

`pending` 경로를 짚는 시나리오가 기존 698개에 하나도 없어서 만들었다. 뷰 반경은
`server_world.rs` 의 `VIEW_DISTANCE = 2` 이고 `ChunkView::contains(pos, false)` 는
`dx² + dz² < 4` 이므로 청크 3 은 밖, 청크 2 는 안이다.

- `ann` (수신자) `x=1.5` → 청크 0, `bob` (소스) `x=49.5` → 청크 3, `carol` `x=49.5, z=18.5`
- 틱 1: `attribute bob minecraft:waypoint_transmit_range base set 4096` (bob 을 `Fast` 소스로)
- 틱 5: `tp bob 33.5` → 청크 2. 청크 연결이 유지되고 `pending` 이 선다
- 틱 6: `tp carol 50.5` → carol 만 움직인다. `ann` 은 `unchanged` 이므로 `due` 가 bob 을
  제외해야 한다
- 틱 7: `tp ann 2.5` → 같은 청크 안에서 이동. 판정 예정이므로 바닐라는 블록 연결로 다시 만든다
- 틱 9: `tp ann 3.5`, 틱 11: `tp bob 34.5`

`cargo xtask golden regen locator_bar_chunk_into_view` → EXIT 0, `goldens: all current`,
`KEYS.toml` 에 키 1줄 추가.

## 4. 검증

| 항목 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | EXIT 0, 새 경고 0건 |
| `cargo test -p soulshale-server --lib` | 127 passed, 0 failed |
| `parity fast_scenarios` 단일(`locator_bar_crowd_azimuth`) | ok in 6.435 s |
| `parity fast_scenarios` 단일(`locator_bar_chunk_into_view`) | ok |
| `parity fast_scenarios` 전체 | `test result: ok. 1 passed; 0 failed`, 135.69 s, 시나리오 699개 ok |
| `scenarios/divergences/locator_bar_crowd_azimuth.toml` | 삭제 (러너가 "matches the golden now: remove …" 로 보고) |

전체 fast 티어는 698 → 699 개가 되었다(새 시나리오 1개). 알려진 디버전스 5건
(`mob_raid_first_wave` 틱 576, `pillars_of_fortune`·`_fuzz1`·`_fuzz2` 틱 1,
`player_death_drops_all_slots` 틱 21)은 그대로다.

## 5. 변이 시험

구현을 되돌려 시험이 실패하는지 확인했다. 단일 시나리오 실행
(`SOULSHALE_SCENARIO=<name>`, 약 2 s)으로 돌렸다.

| # | 변이 | 대상 시나리오 | 결과 |
|---|---|---|---|
| M1 | `pre` 뷰 덮어쓰기 끔 (`if pre && false`) | `locator_bar_crowd_azimuth` | **검출** — 틱 6 divergence 복귀, 틱 12/15/34 추가 |
| M2 | `world.rs` 의 `tick_waypoints_before_tracking` 호출 제거 | `locator_bar_crowd_azimuth` | **검출** — 틱 15/33/34 |
| M3 | `changed` 에 `\|\| self.view != before.view` 복원 | `locator_bar_crowd_azimuth` | **검출** — 틱 6/12/15/34 |
| M4 | `keeps` 의 청크 뷰 항 제거 | `locator_bar_crowd_azimuth` | **검출** — 틱 12 |
| M5 | `judged` 게이트 제거 | `locator_bar_crowd_azimuth` | **검출** — 틱 12 |
| M6 | `pending` 항 제거 | `locator_bar_chunk_into_view` | **검출** — 틱 7 (청크 연결을 블록으로 다시 만들지 않음), 틱 11 |
| M7 | `due` 마스크 제거 (`pending` 을 항상 판정) | `locator_bar_chunk_into_view` | **검출** — 틱 6 에서 한 틱 일찍 끊음 |

M6 은 새 시나리오를 만들기 전에는 **어떤 시나리오로도 검출되지 않았다.** 기존 698개
시나리오는 이 경로를 한 번도 지나지 않는다. M7 도 같은 시나리오로만 검출된다.

## 6. 성능

`git diff c0c4101e HEAD -- crates/soulshale-server crates/soulshale-game crates/soulshale-world
crates/soulshale-protocol crates/soulshale-data` 가 비어 있으므로 `worklog/38` 의
`opt-scale_bench.exe` 는 이 변경의 기준선으로 쓸 수 있다(서버 틱 코드 동일). 아래에서
`base` 라 부른다.

`scale_bench_sweep`, `TICKS=200`, `WARMUP=20`, `MOBS=200`, `HELPERS=7`, 4라운드 ABBA,
`--profile release-fast`. **같은 바이너리를 두 세션에서 잰 값이 12 % 어긋나는 일이 관찰됐으므로
교차 세션 비교는 하지 않고, 세션 안의 인접 쌍만 읽는다.**

### 6.1 세션 A — `base` vs A/B, 200/800/1600 교대

`C:\soulshale-target\wp-abba41.log`.

| 플레이어 | 틱 벽 시간 (base → A/B), 4라운드 | `part_nanos` (base → A/B), 4라운드 | 패킷 |
|---|---|---|---|
| 200 | +1.1 %, +3.4 %, +8.1 %, +4.3 % | +5.5 %, +6.5 %, +10.4 %, +6.6 % | 변화 없음 |
| 800 | +17.3 %, +10.1 %, +12.7 %, +10.4 % | +15.2 %, +8.6 %, +6.9 %, +7.5 % | +512 |
| 1600 | +10.5 %, −2.0 %, −2.3 %, +7.4 % | +3.9 %, +0.1 %, +0.1 %, +4.0 % | +512 |

800p 는 4라운드 모두 +10 % 이상이다. 이 기계의 산포(15 % 미만은 4회 반복으로 확정 불가)를
넘는다. **이 결과만 보면 800p 에서 측정 가능한 비용이 있다.**

### 6.2 세션 B — `pre` 스윕만 끈 변형(`preoff`) vs A/B, 200/800/1600 교대

`world.rs` 의 `tick_waypoints_before_tracking` 호출만 끄고 `judged`/`pending`/`keeps` 는 유지한
측정 전용 변형(`preoff-scale_bench.exe`). `C:\soulshale-target\wp-preoff.log`.

| 플레이어 | 틱 벽 시간 (preoff → A/B), 4라운드 | `part_nanos`, 4라운드 |
|---|---|---|
| 200 | +1.2 %, +3.2 %, +0.1 %, +0.4 % | +6.4 %, +4.5 %, +4.6 %, +2.2 % |
| 800 | +14.4 %, −0.1 %, +0.1 %, +0.5 % | +7.4 %, +1.8 %, −0.6 %, −0.8 % |
| 1600 | +6.5 %, +6.2 %, −6.3 %, +3.3 % | +1.9 %, +1.5 %, −2.5 %, +1.4 % |

800p 의 라운드 1 만 +14.4 % 이고 라운드 2~4 는 ±0.5 % 안이다. 라운드 1 은 세션의 첫 실행이라
`preoff` 쪽이 유난히 빨랐다(8.887 ms, 같은 바이너리의 다른 세션 값 8.309~9.462 ms). 즉
**`pre` 스윕의 비용은 산포 안이다.**

### 6.3 세션 C — `base` vs `preoff`, 800p 전용

`C:\soulshale-target\wp-judged.log`. `judged`/`pending`/`keeps` 의 비용만 본다.

| | 라운드 1 | 라운드 2 | 라운드 3 | 라운드 4 |
|---|---|---|---|---|
| 틱 벽 시간 | −6.2 % | +2.2 % | +6.6 % | −1.4 % |
| `part_nanos` | −0.1 % | +3.4 % | +8.6 % | −0.2 % |

부호가 섞이고 ±9 % 안에 있다. **산포 안이다.** 패킷 수는 base 와 같다(11 052 549).

### 6.4 세션 D — `base` vs A/B, 800p 전용

`C:\soulshale-target\wp-baseab800.log`. 세션 A 와 같은 두 바이너리, 같은 규모, 다만 800p 만.

| | 라운드 1 | 라운드 2 | 라운드 3 | 라운드 4 |
|---|---|---|---|---|
| 틱 벽 시간 | +2.2 % | −8.4 % | +2.2 % | +4.3 % |
| `part_nanos` | +4.4 % | −4.5 % | +1.1 % | +4.1 % |

**산포 안이다.** 세션 A 의 +10~17 % 는 재현되지 않는다. 같은 A/B 바이너리의 800p 평균은
세션 A 에서 10.27 ms, 세션 D 에서 9.17 ms 였다.

### 6.5 결론

- 세션 A 는 800p 에서 일관된 +10~17 % 를 보여 주지만, 같은 비교를 다시 한 세션 D 는
  −8.4~+4.3 % 로 산포 안이다. 세션 B·C 는 각각 `pre` 스윕과 `judged`/`pending` 을 따로
  재도 산포 안이다.
- **이 변경의 성능 비용은 이 기계가 분해할 수 있는 수준 아래다. 몇 퍼센트짜리 효과가 없다는
  것은 확인하지 못했고, 있다는 것도 확인하지 못했다.** 확정하려면 더 조용한 기계이거나
  라운드 수가 더 많아야 한다.
- `state` 해시는 세 규모·네 세션 모두 base 와 동일하다.

### 6.6 패킷 +512 의 출처 — 확인됨

`PACKETS=1` 로 800p 의 클라이언트바운드 패킷 유형표를 뽑았다(`C:\soulshale-target\wp-pkttype.log`).

| | `preoff` | A/B |
|---|---|---|
| `minecraft:waypoint` | 16 459.8 /틱, 765 391 B/틱 | 16 462.4 /틱, 765 498 B/틱 |
| 합계 | 11 052 549 패킷, 242 695 600 B | 11 053 061 패킷, 242 717 104 B |

차이는 `minecraft:waypoint` +2.6 개/틱 × 200틱 ≈ +512 개, +107 B/틱 × 200틱 ≈ +21 504 B
이고 다른 유형은 모두 같다. `preoff` 의 합계가 base 와 같으므로 **+512 는 `judged`/`pending`
이 아니라 `pre` 스윕에서 나온다.**

즉 `scale_bench` 에서도 추적 이전에 무언가 바뀌고 있고, `pre` 스윕이 그것을 **이전 틱의
뷰**로 판정한다. base 는 같은 이동을 추적 이후에 **이번 틱의 뷰**로 판정했다. 이 차이는
패킷 수의 차이로 나타나고, 그것이 바로 이 변경의 목적이다. `scale_bench` 에는 골든이 없으므로
이 +512 가 바닐라가 요구하는 것인지는 `scale_bench` 에서 직접 검증할 수 없다 — 근거는
parity 699개 시나리오(`locator_bar_crowd_azimuth`, `locator_bar_chunk_into_view` 포함)다.

따라서 이 성능 비교는 **같은 작업량 비교가 아니다.** A/B 는 패킷을 512개 더 보낸다.

## 7. `pre` 스윕이 `scale_bench` 에서 하는 일

`scale_bench` 에는 명령이 없고 플레이어의 인바운드 이동은 `tick_connections` 에서 적용되므로
`pre` 스윕이 `changed_slots.is_empty()` 로 조기 반환할 것으로 예상했다. 그러나 §6.6 의
+2.6 개/틱 은 `pre` 스윕이 실제로 판정하고 패킷을 내보낸다는 뜻이다. 추적 이전에 바뀌는 것이
무엇인지는 **특정하지 못했다.** `world.rs` 의 `lap!(self, Chunks)` 앞에는
`self.players.tick_entities`(클라이언트 로드 타임아웃, `spectator::tick`),
`self.survival.tick_entities`, `tick_entity_manager`, 블록 엔티티, `gametest::tick`,
`apply_magic_hurts` 가 있다.

`pre` 스윕은 조기 반환 이전에 `snapshots()` · `prune_mobs()` · `present` 집합 · `gone` 계산을
이미 돌린다. 그런데 §6.2 에 따르면 그 비용은 800p 에서 산포 안이다. 즉 **게이트를 넣어서
회수할 수 있는 양이 이 기계의 측정 능력 아래에 있다.** 그래도 구조적으로는 낭비이므로
게이트 자체는 여전히 가치가 있다(§8.1).

## 8. 남은 문제

1. **`pre` 스윕의 게이트를 넣지 못했다.** 게이트를 넣으려면 "추적 이전에 웨이포인트 입력이
   하나도 바뀌지 않았다"를 싸게 알아야 한다. 그런데 `Entities::waypoint_retrack` 은
   **몹만** 덮는다(`soulshale-game/src/effect/living.rs:811` 의 `store.loc(id)` 경로).
   플레이어의 속성·팀·아이콘·게임 모드·반전·탑승 변화에는 기존 dirty 신호가 없다. 위치
   변화는 `slot_of` 조회로 싸게 볼 수 있지만, 그 나머지를 빠짐없이 덮는 신호 없이는
   게이트가 정확성을 깨뜨린다. 다만 §6.2 에 따르면 회수할 수 있는 양이 이 기계의 측정
   능력 아래이므로, 게이트는 "측정된 병목"이 아니라 "구조적 낭비"로만 우선순위가 있다.
2. **`scale_bench` 에서 추적 이전에 무엇이 바뀌는지 특정하지 못했다.** §6.6 의 +2.6 개/틱
   웨이포인트 패킷이 그 증거다. `lap!(self, Chunks)` 앞의 페이즈 중 어느 것이 플레이어 또는
   송신 몹의 웨이포인트 입력을 바꾸는지 확인해야 한다. 이걸 모르면 게이트의 안전성을
   `scale_bench` 로 시험할 수 없다.
3. `scale_bench` 의 +512 패킷이 바닐라가 요구하는 것인지 `scale_bench` 에서 직접 검증할
   수 없다(골든이 없다). 근거는 parity 699개 시나리오다.
4. 이 divergence 가 명령 텔레포트에만 걸리는지 미확인 — 바닐라에서 클라이언트 이동이 적용되는
   지점을 특정하지 못했다(`PlayerList.tick()` 은 레벨 틱 이후, `Entity.tick()` 에는
   `updateWaypoint` 호출이 없음). 우리 엔진은 인바운드 이동을 `tick_connections` 에서
   적용하므로 `pre` 스윕에 잡히지 않는다.
5. 성능 비교가 세션 간에 재현되지 않았다(§6.5). 같은 바이너리가 두 세션에서 12 % 어긋났다.
   이 변경의 비용을 확정하려면 더 조용한 기계이거나 라운드 수가 더 많아야 한다.
6. `worklog/38` 의 웨이포인트 변경은 틱 벽 시간 개선을 확인하지 못했고, 그 사실은 그대로다.
7. `worklog/38` §6.4 의 `parts` 벽 시간 수치는 여전히 신뢰할 수 없다(같은 정규화로 3배
   어긋남).
8. `JumpCandidates` 박싱의 goat 롱점프 성능 영향 미측정.
9. parity 간헐 실패 1회(18회 중 1회, 이후 20회 연속 통과) 미해결.
10. Bulk 골든은 저장소에 없다 — 깨끗한 체크아웃에서 `bulk_scenarios` 는
    `cargo xtask golden regen --bulk` 선행이 필요하다.
11. 알려진 디버전스 5건은 그대로다.
12. 커버리지 한계: 699개 fast 시나리오가 바닐라 게임플레이 명령어의 약 71.5 % 만 실행한다.
