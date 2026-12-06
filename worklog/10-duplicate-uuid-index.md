# 10 — 중복 UUID 전역 카운터 → UUID별 카운트

날짜: 2026-12-05
대상: `crates/soulshale-world/src/entity/mod.rs` (`EntityStore`)
측정 코드: 같은 파일의 `duplicate_uuid_despawn_bench` (`#[ignore]`)

## 목적

`EntityStore` 는 UUID → 엔티티 인덱스(`by_uuid`)를 유지한다.
UUID 가 중복되면 `by_uuid` 는 그중 하나만 가리키고, 나머지는 인덱스 밖에 있다.
인덱스가 가리키던 엔티티가 나가면 남은 엔티티 하나를 다시 인덱스에 올려야 한다.

기존 구현은 "인덱스 밖에 있는 엔티티 수"를 **저장소 전체에 대한 하나의 정수**
`duplicate_uuids: usize` 로 세고, 인덱스가 가리키던 엔티티가 나갈 때마다
다음과 같이 판단했다.

```rust
self.by_uuid.remove(&uuid);
if self.duplicate_uuids > 0 {
    self.index_duplicate(id, uuid);   // (0..core.id.len()).find(...) — 전체 O(N) 스캔
}
```

`duplicate_uuids` 가 **전역 카운터**이므로,
레벨 어디에든 중복 UUID 가 하나라도 있으면
**고유 UUID 를 가진 엔티티를 제거할 때마다** 전체 스캔이 일어난다.
그 UUID 의 다른 엔티티를 찾지 못하므로 `find` 가 끝까지 훑고 `None` 을 돌려준다.

## 재현

`/summon ... {UUID:[I;...]}` 를 같은 UUID 로 두 번 실행하면 원격 플레이어가 만들 수 있다.
그 뒤 엔티티가 대량으로 제거되면(몬스터 자연 despawn, 청크 언로드) 스파이크가 된다.

```
cargo test -p soulshale-world --profile release-fast --lib -- --ignored duplicate_uuid_despawn_bench --nocapture
```

10 000 엔티티, despawn 1 000 회, 7 회 반복 중앙값:

```
duplicate in store: false — median 95 ns/despawn (best 82, worst 157)
duplicate in store: true  — median 3155 ns/despawn (best 3112, worst 3988)
```

**중복 UUID 가 하나라도 있으면 despawn 이 33× 느려진다.**
10 000 엔티티 레벨에서 1 000 건 동시 제거 시 3.2 ms 스파이크.

## 수정

`duplicate_uuids: usize` 를 **UUID 별 카운트** `duplicates: FxHashMap<u128, u32>` 로 바꿨다.
중복이 실제로 있는 UUID 만 항목을 가진다.

불변식: `by_uuid[u]` 는 `u` 를 가진 살아있는 엔티티 중 하나를 가리키고,
`duplicates[u] = (u 를 가진 살아있는 엔티티 수) - 1`.

```rust
fn unindex_uuid(&mut self, id: EntityId, uuid: u128) {
    if self.by_uuid.get(&uuid) != Some(&id) {
        self.unindex_duplicate(uuid);   // 인덱스 밖 엔티티: 카운트만 내린다
        return;
    }
    self.by_uuid.remove(&uuid);
    // 이 UUID 에 실제 중복이 남아 있을 때만 스캔한다.
    if self.duplicates.contains_key(&uuid) {
        self.index_duplicate(id, uuid);
    }
}
```

`spawn` 과 `set_uuid` 의 중복된 `entry` 4줄은 `index_uuid` 하나로 합쳤다.
`index_duplicate` 는 이제 **그 UUID 에 실제 중복이 남아 있을 때만** 실행된다.
흔한 경우(고유 UUID 제거)는 O(1) 이다.

### 동작 변경

**없다.** `by_uuid` 가 가리키는 엔티티의 선택 규칙은 그대로다.
- 처음 들어온 엔티티가 인덱스에 오른다.
- 인덱스가 가리키던 엔티티가 나가면 **행 번호가 가장 작은** 다른 보유자가 올라온다.
  (`index_duplicate` 의 `find` 는 바뀌지 않았다.)

### 메모리

중복이 없으면 `duplicates` 는 빈 맵이다(할당 없음).
중복이 있는 UUID 하나당 항목 하나. `shrink_to_fit` 에 추가했다.

## 검증

### 시험 4개 (신규)

| 시험 | 확인하는 것 |
|---|---|
| `the_index_names_what_the_flat_counter_index_named` | 무작위 spawn/despawn/set_uuid 20 000단계(UUID 풀 40개)마다 `by_uuid` 가 **옛 평면 카운터 구현과 같은 엔티티**를 가리키는가. 행 순서(`swap_remove`)까지 모델과 일치하는지 매단계 검사 |
| `a_unique_uuid_leaves_without_scanning_for_a_duplicate_somewhere_else` | 다른 UUID 에 중복이 있어도, 고유 UUID 엔티티 100개 제거 시 `index_duplicate` 호출 0회 |
| `a_second_holder_takes_over_when_the_named_one_leaves` | 3중 보유에서 인계 2회, 스캔 2회, 마지막 보유자는 스캔 없이 나감 |
| `set_uuid_counts_duplicates_per_uuid` | `set_uuid` 로 중복이 생기고 인계되는 경로의 카운트 |

`#[cfg(test)]` 스레드 로컬 계수기 `DUPLICATE_SCANS` + `duplicate_scans()` / `reset_duplicate_scans()`.

`soulshale-world --lib`: **18 passed, 0 failed, 1 ignored** (기존 14 + 신규 4).

### 변이 시험 3개 (모두 검출)

| 변이 | 검출한 시험 |
|---|---|
| A: `duplicates.contains_key(&uuid)` → `!duplicates.is_empty()` | `a_unique_uuid_leaves_without_scanning…` (스캔 100회) |
| B: `index_uuid` 가 중복을 세지 않음 | 4개 시험 **전부** |
| C: `index_duplicate` 가 인계 시 카운트를 내리지 않음 | `a_second_holder_takes_over…`, `set_uuid_counts_duplicates_per_uuid` |

변이 C 는 차등 시험으로 **잡히지 않는다.** `by_uuid` 가 가리키는 엔티티는 변하지 않고
카운트만 틀어지기 때문이다. 그래서 카운트를 직접 단언하는 시험을 따로 두었다.

### 교대(paired) 측정

`worklog/00` 의 원칙대로 별도 실행 파일 2개 + 워밍업 + 5짝 교대.
기준선은 **변이 A** 다. 옛 코드의 `duplicate_uuids > 0` 조건을 새 맵 위에서
`!duplicates.is_empty()` 로 옮긴 것으로, 측정 대상인 스캔 조건만 되돌린 것이다.
(옛 코드를 그대로 되돌리면 시험이 컴파일되지 않는다.)

```
cargo test -p soulshale-world --profile release-fast --lib --no-run
Copy-Item C:\soulshale-target\release-fast\deps\soulshale_world-<hash>.exe C:\soulshale-target\bench-world-improved.exe
# 변이 A 적용 후 같은 명령으로 bench-world-baseline.exe
```

엔티티 10 000, despawn 1 000회, 7회 반복의 중앙값 (ns/despawn):

| 짝 | 기준선 (중복 있음) | 개선 후 (중복 있음) | 배율 |
|---:|---:|---:|---:|
| 1 | 3 253 | 109 | 29.8× |
| 2 | 3 181 | 96 | 33.1× |
| 3 | 3 209 | 107 | 30.0× |
| 4 | 3 747 | 111 | 33.8× |
| 5 | 3 610 | 105 | 34.4× |
| **중앙값** | **3 253** | **107** | **30.4×** |

중복이 **없을** 때(회귀 확인):

| 짝 | 기준선 | 개선 후 |
|---:|---:|---:|
| 1 | 103 | 94 |
| 2 | 94 | 98 |
| 3 | 92 | 98 |
| 4 | 103 | 105 |
| 5 | 106 | 101 |
| 중앙값 | 103 | 98 |

**중복이 없는 흔한 경로의 비용은 변하지 않았다**(잡음 범위).
중복이 있을 때만 30.4× 빨라진다.
1 000건 동시 제거 기준 3.25 ms → 0.11 ms.

### 린트

`cargo clippy -p soulshale-world --all-targets` 에서
`entity/mod.rs` 의 남은 경고는 6행(문서 백틱), 552행(`row as u32`), 1020행(`n as f64`) —
모두 기존 코드다. 새 코드에서 `Rng::below` 의 `u64 → usize` 캐스트와
벤치마크의 `range_plus_one` 은 고쳤다.

## 남는 문제

- **중복 UUID 자체는 남는다.** `by_uuid` 는 여전히 중복 시 하나만 가리킨다.
  Vanilla `EntityLookup` 도 마찬가지지만, `/summon` 으로 UUID 를 지정할 수 있는
  서버에서는 운영 정책(중복 UUID 거부 또는 재할당)이 필요할 수 있다.
  **이 문서 범위 밖이다.**
- 중복이 남아 있는 UUID 를 제거할 때는 여전히 스캔한다.
  다만 이제 그 UUID 에 실제 중복이 있을 때만, 그리고 제거되는 엔티티가
  `by_uuid` 가 가리키던 엔티티일 때만이다.
  3중 보유라면 인계마다 스캔한다.

## 미검증

- 실제 서버 틱 시간 효과는 측정하지 않았다. 위 수치는 마이크로 벤치마크다.
- 실제 플레이어가 `/summon` 으로 중복 UUID 를 만드는 경로 전체를 실행해 보지 않았다.
  벤치마크는 `EntityStore` 에 직접 spawn 한다.
- `crates/soulshale-game/src/level/entity_storage.rs:268-270, 284-286` 의
  `columns.uuid.iter().rposition(|&u| u == uuid)` 는 **별개 문제**로 남아 있다.
  `by_uuid` 는 중복 UUID 시 *첫* 엔티티를 가리키므로 `rposition`(마지막)과 의미가 달라
  단순 대체할 수 없다. **측정하지 않았다.**

### 부기: 감사 항목 "스케일링 #4" 의 `rposition` 은 대개 O(N) 이 아니다

코드 리딩으로 확인한 사실(측정 아님):

- `EntityStore::spawn` 은 `core.uuid.push(...)` 로 **끝에 추가**한다.
  (worklog/10 의 차등 시험이 행 순서를 모델과 매단계 대조하므로 이 전제는 시험으로 확인된다.)
- `load_with_passengers`(`entity_storage.rs:340-381`)는 **루트를 먼저** spawn 하고
  승객을 그 뒤에 spawn 한다.
- 따라서 `add_fresh_entity` / `load_travelled_entity` 의 `rposition` 은
  방금 넣은 엔티티를 **뒤에서 몇 행 만에** 찾는다. 비용은 O(승객 수)다.

O(N) 이 되는 경우는 둘뿐이다.

1. `load_new_entity` 의 플러그인 분기(`entity_storage.rs:228-237`)에서
   `spawned()` 가 스폰을 **취소**해 엔티티가 사라진 경우.
   그러면 `rposition` 은 아무것도 찾지 못하고 처음까지 훑는다. 반환값은 `None` 으로 옳다.
2. 스폰 이벤트 중에 플러그인이 그 뒤로 대량의 엔티티를 spawn 한 경우.

둘 다 플러그인 의존이고 명령어 속도 제한(500 패킷/s, 7/s 리필)으로 호출 빈도가 묶여 있다.
**측정하지 않았고, 지금 고치지 않는다.**

### 부기: `discard_duplicate_uuids` 는 `by_uuid` 의 "첫 엔티티" semantics 에 의존한다

`entity_storage.rs:387-404` 는 방금 로드한 엔티티가 `by_uuid` 에 이름이 올라가지 않았으면
중복으로 보고 버린다(`PersistentEntitySectionManager.addEntityUuid`).
즉 **`by_uuid` 가 첫 보유자를 가리킨다는 것이 게임 로직의 전제**다.
이번 변경은 그 선택 규칙을 바꾸지 않았고, 차등 시험이 옛 구현과 동일함을 확인한다.
`duplicates` 가 UUID 별 카운트여도 이 전제는 유지된다.

