# 01 — POI 조회: 차원 전체 섹션 스캔 제거

날짜: 2026-12-05
대상: `crates/soulshale-game/src/poi.rs`

## 목적

`PoiManager` 의 조회·저장·언로드가 **차원 전체의 POI 섹션 맵을 매번 전수 순회**하고 있었다.
쿼리 비용이 "읽는 청크 수"가 아니라 "로드된 POI 섹션 수"에 비례했기 때문에,
마을·주민·벌·레이드가 있는 서버에서 틱 시간이 로드 면적에 따라 증가했다.

## 발견 경위

1. `docs/architecture/region-threading.md` 의 측정에서 엔티티 틱이 남은 최대 직렬 구간으로 지목됨
2. 외부 연구에서 같은 병목이 보고됨: Tsuruta (2026), *How many cores can a Minecraft server use?*
   — "빈 POI 검색을 기억"하는 패치만으로 Folia 군집 지역 11배, Paper 1.6배
3. `poi.rs` 의 `in_chunk` / `save_chunk` / `unload_chunk` 를 읽고 O(N) 전수 스캔 확인

## 기존 구현의 문제

```rust
// in_chunk (기존)
let mut ys: Vec<i32> = self
    .sections                              // FxHashMap<SectionPos, PoiSection> — 차원 전체
    .keys()
    .filter(|s| s.x == chunk.x && s.z == chunk.z)
    .map(|s| s.y)
    .collect();
ys.sort_unstable();
```

- `in_square`/`in_range` 은 반경마다 `(2*(r/16+1)+1)²` 개의 청크를 방문한다.
  반경 48 → 9×9 = **81청크**.
- 각 청크마다 `sections` 의 **모든 키**를 순회한다.
- 따라서 반경 48 조회 1회 = 81 × (로드된 POI 섹션 수) 번의 해시 키 방문.
- `save_chunk` 도 같은 전수 스캔, `unload_chunk` 는 `retain` 으로 전체 순회.

## 구현한 변경

`PoiManager` 에 청크 컬럼 인덱스를 추가했다.

```rust
/// The section ys of every chunk column, ascending.
columns: FxHashMap<ChunkPos, Vec<i32>>,
```

- `register_section` / `insert_section` 헬퍼로 `sections` 삽입 경로를 단일화했다.
  `sections` 에 들어가는 모든 경로(`load_chunk` 3곳, `add` 의 `entry`)가 인덱스를 갱신한다.
- `in_chunk`: `columns.get(&chunk)` 로 그 청크의 y 목록만 순회. 오름차순이 유지되므로
  Vanilla 의 순서(청크 x → z, 섹션 아래에서 위로)가 그대로 보존된다.
- `save_chunk`: 같은 인덱스를 사용, 정렬 불필요(`debug_assert!` 로 불변식 확인).
- `unload_chunk`: `retain` 대신 인덱스가 알려 주는 섹션만 제거.

**동작 변경 없음.** 순수 최적화이며 게임 작업량·결과·순서가 바뀌지 않는다.
프로필·규칙 카탈로그 변경 없음.

## 검증

### 동등성 시험 (신규 2개, `poi.rs` tests)

- `column_index_answers_queries_like_a_full_scan`
  — 6개 중심점 × 6개 반경(0, 1, 15, 16, 17, 48) × 3개 Occupancy × 2개 술어에 대해
  `in_range` / `in_square` 결과를 **전수 스캔 참조 구현**과 비교한다.
  참조 구현은 테스트 안에 옛 알고리즘을 그대로 옮겨 둔 것이다.
- `column_index_follows_unload_and_reload`
  — 언로드 후 인덱스 정합성, 언로드된 청크가 더 이상 응답하지 않음,
  `save_chunk` 의 섹션 키 순서(오름차순), 재로드 후 인덱스 복원을 확인한다.
- `assert_index_matches` — `sections` 와 `columns` 가 서로 정확히 대응하고
  각 컬럼이 오름차순임을 전수 확인한다(불변식 검사).

```
running 5 tests
test poi::tests::types_of_states ... ok
test poi::tests::java_hash_set_order ... ok
test poi::tests::tickets_and_village_distance ... ok
test poi::tests::column_index_follows_unload_and_reload ... ok
test poi::tests::column_index_answers_queries_like_a_full_scan ... ok
test result: ok. 5 passed; 0 failed
```

### 성능 (신규 벤치마크 `crates/soulshale-game/benches/poi.rs`)

`cargo bench --profile release-fast -p soulshale-game --bench poi`
동일 머신(8 논리 코어, Windows), 100 샘플, 중앙값. 월드는 `side × side` 청크가 로드되고
각 청크가 POI 섹션 2개를 가지며, 주민의 직업 사이트 검색(반경 48)을 측정한다.

| 시나리오 | 변경 전 | 변경 후 | 배율 |
|---|---:|---:|---:|
| 16×16 (512 섹션) `in_range_48` | 35.143 µs | 7.997 µs | **4.4×** |
| 16×16 (512 섹션) `find_closest_48` | 33.617 µs | 7.544 µs | **4.5×** |
| 48×48 (4 608 섹션) `in_range_48` | 493.921 µs | 9.761 µs | **50.6×** |
| 48×48 (4 608 섹션) `find_closest_48` | 492.156 µs | 9.857 µs | **49.9×** |

핵심은 배율보다 **확장성**이다. 섹션이 9배 늘어나도 변경 전에는 14배 느려졌지만
변경 후에는 1.2배만 느려진다. 즉 조회 비용이 로드 면적에서 분리되었다.

### 측정 신뢰도에 대한 주의 (`worklog/03` 에서 뒤늦게 확인)

이 표는 기준선과 개선 후를 **연달아** 측정했다. 이후 `worklog/03` 에서
같은 코드를 다시 측정하니 머신 상태에 따라 수치가 **25% 흔들리는** 것을 확인했다.
따라서 이 표의 배율(4.4×–50.6×)도 ±25% 정도의 불확실성을 가진다.
다만 배율이 흔들림 폭보다 훨씬 크고, **확장성 결론(섹션 9배 증가 시 14배 vs 1.2배)은
같은 실행 안에서 비교한 것이므로 그대로 유효하다.**
정확한 수치가 필요하면 교대(paired) 실행으로 다시 측정해야 한다.
**재측정하지 않았다.**

## 한계와 남은 문제

- 이 측정은 **마이크로 벤치마크**다. 실제 서버 틱에서 주민·벌·레이드가 이 경로를
  얼마나 타는지에 따라 체감 이득이 달라진다. 실제 서버 부하(400 주민 마을,
  분산 플레이어)에서의 틱 시간 변화는 아직 측정하지 않았다.
- `find_closest` / `take` / `find` 은 여전히 `in_range` 로 반경 안의 모든 레코드를
  `Vec` 으로 모은 뒤 쓴다. Vanilla 는 스트림으로 처리하므로 할당을 피할 수 있다.
  두 번째 개선 후보로 남겨 둔다.
- `sections_to_village` 은 호출마다 13×13 = 169회 해시 조회를 한다. 월드 크기와
  무관하므로 이번 범위 밖이지만, 호출 빈도가 높으면 인덱스 후보가 된다.

## 출처·라이선스

- 알고리즘(청크 컬럼별 섹션 인덱스)은 이 저장소의 다른 부분
  (`EntityStore` 의 `SectionIndex`, `NearbyPlayers` 의 청크 인덱스)이 이미 쓰는
  패턴을 POI 에 적용한 것이다. 외부 코드 이식 없음.
- 참고 문헌: Tsuruta (2026), *How many cores can a Minecraft server use?* (Zenodo) —
  빈 POI 검색 메모화의 효과. 이 작업은 그 패치를 이식한 것이 아니라
  같은 병목을 독립적으로 찾아 독자적으로 구현한 것이다.
