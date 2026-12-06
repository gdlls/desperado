# 05 — 열린 컨테이너 재확인: 전체 몹·플레이어 스캔을 섹션 인덱스로 대체

날짜: 2026-12-05
대상: `crates/soulshale-game/src/block/container.rs`

## 목적

감사(스케일링 병목 #3)에서 `container.rs` 의 `recheck_open` 이
**열린 컨테이너마다 5틱마다 차원의 모든 플레이어와 모든 몹을 순회**하는 것을 찾았다.
상자·통·엔더 상자가 뷰어를 가진 동안 계속 예약 틱을 걸어 두므로,
열린 컨테이너 수 × (플레이어 + 몹) / 5 가 매 틱 비용이 된다.

## 기존 구현의 문제

```rust
for (id, p) in level.entities.players.iter() { ... }   // 모든 플레이어
for (id, m) in level.entities.mobs.iter() {            // 모든 몹
    if m.kind != crate::mob::Kind::CopperGolem || !near(level, id) { continue; }
    ...
}
```

- 몹 루프는 `m.kind` 만 읽고 대부분 즉시 탈락한다. 그래도 `MobData`(1 856 바이트)를
  1 856 바이트 간격으로 훑는다(`worklog/04` 참고).
- 플레이어 루프는 관전 모드가 아니면 `near()` 를 호출해 `store.get(id)` + AABB 비교를 한다.
- 뷰어를 가질 수 있는 것은 **플레이어와 구리 골렘뿐**인데도 전체를 본다.

## 구현한 변경

`near()` 판정은 순수 공간 조건이므로, 이미 존재하는 `EntityStore` 의 섹션 인덱스
(`for_each_of_kinds_in`)로 대체했다. 이 저장소의 다른 핫패스
(`mob/common.rs` 의 목표 선택, `block/piston/moving.rs`)가 이미 쓰는 방식이다.

```rust
static VIEWERS: LazyLock<KindSet> = LazyLock::new(|| {
    KindSet::of(&[entity_ids::PLAYER, crate::mob::Kind::CopperGolem.type_id()])
});

let area = Aabb::new(/* 블록을 4.5 + 4 만큼 부풀린 상자 */);
let ents = &level.entities;
let mut count = 0;
ents.store.for_each_of_kinds_in(&area, &VIEWERS, |id| {
    if let Some(p) = ents.player(id) { /* 관전 모드 제외, 이 컨테이너를 보고 있으면 +1 */ }
    else if let Some(m) = ents.mob(id) { /* 구리 골렘이고 opened_chest 가 이 위치면 +1 */ }
});
```

`for_each_intersecting_of` 는 섹션의 `present` 종류 집합이 `VIEWERS` 와 겹치지 않으면
섹션 전체를 건너뛴다. 돼지만 수천 마리 있는 월드에서는 **해시 조회 몇 번으로 끝난다.**

### 동작 동등성 근거

- 기존 `near()` 는 `b.max_x > min.x && b.min_x < max.x && ...` — `Aabb::intersects` 와
  **같은 엄격 부등식**이다(면이 닿기만 하면 교차하지 않음).
- 각 엔티티는 자기 위치를 포함한 섹션 **하나에만** 등록된다
  (`EntityStore::spawn` 의 `sections.insert(section_of(new.pos), ...)`).
  따라서 섹션 순회가 같은 엔티티를 두 번 내놓지 않는다.
- `for_each_section_near` 는 질의 상자를 x/z 로 2, y 로 4 만큼 더 부풀려
  상자가 자기 섹션 밖으로 뻗은 엔티티를 놓치지 않는다.
- 세는 값은 순서와 무관한 합계다.

**동작 변경 없음.** 순수 최적화이며 프로필·규칙 카탈로그 변경 없음.

### 가정한 것 (검증하지 못한 부분)

- 섹션 인덱스의 `section.boxes` 가 `store.core.aabb` 와 항상 같다고 가정했다.
  `for_each_in`(전체 부분집합) 경로가 이미 같은 가정을 쓰므로 받아들였다.
  **두 값이 어긋나는 경우를 만드는 시험은 작성하지 않았다.**
- 플레이어 쪽 경로(관전 모드, `inventory.container`)는 시험에서 직접 실행하지 못했다.
  평면 레벨 시험에 플레이어를 세우는 방법이 필요해 보류했다.
  **미검증.** 플레이어는 구리 골렘과 같은 `near()` 판정을 쓰므로
  공간 판정 자체는 시험으로 고정되어 있다.

## 검증

### 동등성 시험 (신규 1개)

`container::tests::the_section_index_finds_the_viewers_a_full_scan_finds`

- 구리 골렘·돼지·소·양 900마리를 각 축 −20..20 에 무작위로 세운다.
  일부만 상자의 ±8.5 안에 들어오고, 일부는 상자만 걸친다.
- 구리 골렘 3마리 중 2마리에게 `opened_chest` 를 준다. 그중 절반은
  `ContainerRef::Double(다른 위치, 상자)` 로 **두 번째 절반**으로 이름을 올린다.
- 참조 구현(차원 전체 몹 순회 + `store.get(id).aabb().intersects(area)`)의 합계와
  `recheck_open` 이 블록 엔티티에 기록한 `openers` 를 비교한다.

```
test block::container::tests::the_section_index_finds_the_viewers_a_full_scan_finds ... ok
test result: ok. 1 passed; 0 failed
```

### 변이 시험

| 변이 | 검출 |
|---|---|
| `VIEWERS` 에서 구리 골렘 제거 | 검출 (`left: 0, right: 63`) |
| 범위 `4.5 + 4.0` → `4.5 + 1.0` | 검출 (`left: 32, right: 63`) |

### 성능 (신규 `#[ignore]` 벤치마크 `recheck_open_bench`)

`cargo test -p soulshale-game --profile release-fast --lib -- --ignored recheck_open_bench --nocapture`

부하: 평면 월드에 돼지 **4 096마리**(64×64 격자) + 가운데 상자 1개.
`recheck_open` 을 20 000회 호출. 뷰어는 0명이므로 순수 조회 비용만 잰다.
기준선은 구현만 되돌려(시험 모듈은 유지) 별도 실행 파일로 만들고,
**워밍업 1회 후 5짝 교대 실행**했다(`worklog/03` 의 방법).

| | 전체 스캔 | 섹션 인덱스 | 배율 |
|---|---:|---:|---:|
| 재확인 1회 (5짝 평균) | **3.372 µs** | **70 ns** | **48.2×** |
| 몹당 | 0.82 ns | 0.02 ns | — |

짝별:

```
짝 1: 3.152µs → 67ns  (47.0×)
짝 2: 3.190µs → 74ns  (43.1×)
짝 3: 4.337µs → 69ns  (62.9×)
짝 4: 3.149µs → 67ns  (47.0×)
짝 5: 3.032µs → 73ns  (41.5×)
```

**다섯 짝 모두에서 41–63× 빨랐다.**

### 실제 틱에 주는 효과 (추정, 측정하지 않음)

열린 컨테이너 C개, 몹 M마리일 때 틱당 비용은 `C × 3.37 µs × (M/4096) / 5`.
M = 4 096, C = 20 이면 13.5 µs/틱. C = 200 이면 135 µs/틱.
섹션 인덱스에서는 C = 200 이어도 2.8 µs/틱.
**이 추정치는 실제 서버에서 검증하지 않았다.**

## 한계와 남은 문제

- **플레이어 경로 미검증** (위 참조).
- 이 측정은 마이크로 벤치마크다. 컨테이너가 실제로 얼마나 열려 있는지는 서버마다 다르다.
- 구리 골렘이 한 섹션에 수백 마리 밀집하면 `for_each_intersecting_of` 가
  그 섹션의 `kinds` 열을 훑는다. 그 경우에도 전체 몹 스캔보다는 훨씬 싸지만
  O(밀집도) 항이 남는다. **밀집 시나리오는 측정하지 않았다.**

## `worklog/04` 와의 대비

`block_shape_changed` 는 같은 "전체 몹 스캔" 패턴이지만 **최적화하지 않았다.**
판정이 몹 위치와 경로 끝, 남은 경로 길이에 의존해 섹션 인덱스로 답할 수 없고,
안전한 인덱스를 만들려면 `nav.path` 후킹이 필요하기 때문이다.
`recheck_open` 은 판정이 순수 공간 조건이라 기존 인덱스로 정확히 답할 수 있었다.
**같은 겉모습의 병목도 판정의 성질에 따라 해법이 달라진다.**

## 출처·라이선스

- 외부 코드 이식 없음. `EntityStore::for_each_of_kinds_in` 은 이 저장소의 기존 공개 API다.
