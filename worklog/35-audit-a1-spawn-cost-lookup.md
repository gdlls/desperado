# 35. 감사 A-1 — `create_state` 의 스폰 비용 조회 제거

`worklog/34` §2.1 이 지목한 최우선 후보를 구현하고 측정했다. **프로덕션 코드 변경은
`crates/soulshale-game/src/mob/spawn.rs` 한 곳이다.**

## 1. 목적

`worklog/34` §2.1: `create_state` 가 `level.entities.all_mobs()` 로 **매 틱** 자연 생성 상태를
만든다. 그 안에서 몹마다 `spawn_cost(level, table, e.kind(), block)` 를 호출한다.

`spawn_cost` 는 (1) `rough_biome(level, pos)` — 청크 해시 조회 + 섹션 인덱스 + 바이옴 배열 읽기,
(2) `table.biome(id)` — `Vec` 인덱스, (3) `BiomeSpawns::spawn_cost(t)` — `spawn_costs` 선형
탐색을 한다. 그런데 엔드와 오버월드 대부분의 바이옴은 `spawn_costs` 가 **비어 있다**
(`the_end.json` 의 `spawn_costs = {}` 를 `worklog/33` §7 에서 직접 확인했다). 그러면 이 세
단계는 **대부분의 몹에서 아무 일도 하지 않고 해시 조회와 배열 읽기만 한다.**

## 2. 구현

`SpawnTable` 에 `costs: OnceLock<bool>` 를 추가했다. `overridden`·`walk` 와 같은 "처음 쓸 때
계산하고 나중에는 읽기만 한다"는 패턴이다.

```rust
/// Whether any biome has a spawn cost (`spawn_costs`). Without one, [`spawn_cost`] is
/// `None` for every type at every position, and reading the rough biome of a position
/// first is work for nothing.
fn any_cost(&self) -> bool {
    *self
        .costs
        .get_or_init(|| self.biomes.iter().any(|b| !b.spawn_costs.is_empty()))
}
```

`spawn_cost` 는 맨 앞에서 이 플래그를 보고 `None` 을 돌려준다.

**이것은 동작을 바꾸지 않는다.** 비용이 하나도 없는 테이블이면 `spawn_cost` 는 원래도 모든
타입·모든 위치에서 `None` 이다. 플래그가 `false` 일 때 건너뛰는 계산은 결과에 영향을 주지
않는다.

## 3. 검증

### 3.1 변이 시험

`any_cost` 를 `false` 로 고정하면(최적화가 너무 공격적으로 작동하는 경우) 새 회귀 테스트
`a_table_without_costs_answers_none_everywhere` 가 실패해야 한다.

```
thread '...a_table_without_costs_answers_none_everywhere' panicked at natural.rs:1220:13:
assertion `left == right` failed: BlockPos { x: 0, y: -60, z: 0 }
  left: None
 right: Some((1.0, 1.0))
test result: FAILED. 0 passed; 1 failed
```

**변이가 정확히 잡혔다.** 이후 원래 구현으로 되돌렸다.

### 3.2 회귀

| 항목 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | EXIT 0 |
| `soulshale-game --lib` | 582 passed / 0 failed / 14 ignored (61.13 s) |
| `soulshale-server --lib` | 127 passed / 0 failed (3.32 s) |
| `soulshale-test --lib --no-fail-fast` | 10 passed / 0 failed (1.73 s) |
| parity `fast_scenarios` (`release-fast`) | 697 시나리오 ok, test result ok (133.94 s), EXIT 0 |
| `a_table_without_costs_answers_none_everywhere` | 통과 |

`soulshale-game` 에서 새로 나온 경고는 0건이다. parity 는 이번으로 18회 연속 통과했다
(`worklog/33` 의 간헐 실패 1회는 이후 재현되지 않았다).

## 4. 성능 — `release-fast`

두 개의 `#[ignore]` 마이크로 벤치마크를 `natural.rs` 의 `cost_bench` 모듈에 추가했다.

```
cargo test -p soulshale-game --profile release-fast --lib -- \
  --ignored spawn_cost_lookup create_state_cost --nocapture
```

### 4.1 조회 하나당

`spawn_cost` 를 65 536회 호출, 200 ABBA 라운드. 비용이 있는 테이블과 없는 테이블을 번갈아
재서, **제거된 작업만** 잰다.

```
--- one spawn_cost lookup, 200 ABBA rounds of 65536 calls ---
table without a spawn cost: 1.78 ns
table with a spawn cost:    7.86 ns
taken out of a lookup:      6.09 ns (77.4 %)
```

### 4.2 `create_state` 전체

몹 20 000마리, 200회.

```
--- create_state over 20000 mobs, 200 passes ---
mobs in the world: 20000
per mob: 13.3 ns best, 15.8 ns mean
per tick at 20000 mobs: 265.3 us best, 316.0 us mean
```

`create_state` 는 이제 몹당 13.3 ns 이고 그중 `spawn_cost` 는 1.78 ns 다. 변경 전에는
13.3 − 1.78 + 7.86 = **19.38 ns** 였을 것이므로, **`create_state` 는 31.4 % 싸졌다.**

### 4.3 틱당 환산

| 몹 수 | 제거된 시간/틱 |
|---|---|
| 200 | 1.22 µs |
| 20 000 | 121.7 µs |

### 4.4 디버그 프로필 수치 (참고, 성능 비교에는 쓰지 않는다)

같은 벤치마크를 `dev` 프로필로 돌리면 조회당 7.18 ns / 86.18 ns(제거 79.00 ns),
`create_state` 몹당 182.2 ns 가 나온다. **디버그 수치는 최적화 비교에 쓸 수 없다.** 위 §4.1~§4.3
은 전부 `release-fast` 로 다시 잰 값이다.

## 5. 해석 — 감사 A-1 의 심각도 정정

`worklog/34` 는 A-1 을 "최우선"으로 지목했다. **측정 결과 이 순위는 과했다.**

- `release-fast` 에서 `create_state` 는 몹당 13.3 ns 이다. 몹 20 000마리에서 틱당 265 µs,
  즉 50 ms 틱 예산의 0.5 % 다.
- 구조적으로는 분명히 "월드 크기에 비례하는 매 틱 전체 순회"지만, **지배적 비용은 아니다.**
- `scale_bench` 의 200몹 구성에서는 제거된 시간이 틱당 1.22 µs, 즉 약 3.3 ms 틱의 0.04 % 다.
  이 기계의 산포(15 % 미만은 4회 반복으로 확정 불가)보다 훨씬 작으므로, **엔드 투엔드 벽 시간
  효과는 측정하지 않았고 측정할 수도 없다.** 위 수치는 전부 격리된 마이크로 벤치마크의 값이다.

**따라서 이 최적화의 가치는 "큰 몹 수에서의 누적 절감"이지 "지금 벤치마크의 벽 시간 개선"이
아니다.** 그 차이를 숨기지 않는다.

## 6. 남은 비용 — 다음 후보

`create_state` 몹당 13.3 ns 중 `spawn_cost` 는 이제 1.78 ns 이다. 남은 것은:

1. `counts_for_caps` — `level.entities.vehicle_of(id)` 와 `level.entities.is_leashed(id)`,
   즉 **해시 조회 2회**(`spawn.rs:880-885`). 두 맵이 비어 있으면 건너뛸 수 있다.
   `Entities::any_leashes()` 는 이미 있다.
2. `Category::of(e.kind())` — `Category::by_name(t.info().category)`, 즉 **문자열 7분기 비교**.
3. `spawner.mob_chunks.entry(chunk).or_insert([0; 7])` — 몹마다 해시 삽입.
4. `level.chunks.is_loaded_full(chunk)` — 청크 맵 조회.

**이것들은 손대지 않았다.** 20 000몹에서 `create_state` 전체가 265 µs/틱이므로, 남은
후보를 더 줄여도 틱 예산 대비 이득이 작다. 실제 병목을 찾으려면 `worklog/34` §2 의 다른
항목(A-2 의 매 틱 `all_players()` 20여 곳, A-5 의 매 틱 새 `Vec`)을 **측정**으로 순위화해야
한다. 구조적 목록만으로는 A-1 처럼 과대평가될 수 있다.

## 7. 변경 파일

- `crates/soulshale-game/src/mob/spawn.rs` — `SpawnTable::costs` 필드, `any_cost()`,
  `spawn_cost` 의 조기 반환. **프로덕션 변경은 이것뿐이다.**
- `crates/soulshale-game/src/mob/spawn/natural.rs` — `#[cfg(test)] mod cost_bench`
  (`spawn_cost_lookup`, `a_table_without_costs_answers_none_everywhere`, `create_state_cost`).
- `worklog/35-audit-a1-spawn-cost-lookup.md` — 이 문서.

## 8. 남은 문제

- 바닐라 참조 측정(이슈 #8 의 남은 절반)은 여전히 없다.
- `worklog/34` §2 의 A-2~A-5 는 **측정 없이 목록으로만** 남아 있다. A-1 의 사례처럼 구조적
  순위와 실제 비용은 다를 수 있으므로, 다음에는 항목별 측정이 먼저다.
- 감사 B 의 B 항(연결 제한자 락 경합)은 미측정, A·D 항은 결정만 하고 구현하지 않았다.
- `JumpCandidates` 박싱의 goat 롱점프 성능 영향 미측정.
- 머지 후 +2.45 % 의 원인 미귀속, parity 간헐 실패(17회 중 1회) 미해결.
