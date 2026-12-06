# 09 — 화로 조리 레시피 선형 탐색: 측정 후 불채택

날짜: 2026-12-05
대상: `crates/soulshale-game/src/recipe/mod.rs`, `crates/soulshale-game/src/block/furnace.rs`
측정 코드: `crates/soulshale-game/src/menu/tests.rs` 의 `cooking_for_bench` (`#[ignore]`)

## 목적

감사(스케일링 #5)는 `furnace.rs:144-149, 463-466` 의
`recipes.cooking.iter().find(|r| r.id == id)` 를 선형 탐색으로 지목했다.
조사하던 중 **감사가 놓친 더 뜨거운 경로**를 찾았다.

`Recipes::cooking_for(kind, input)` 은
`furnace.rs:235` 의 `server_tick` 안에서
**불이 켜진 화로마다 매 틱** 호출된다.

```rust
if is_lit || (has_fuel && has_ingredient) {
    if has_ingredient {
        if let Some(recipe) = recipes.cooking_for(furnace.kind, &furnace.items[0]) {
```

`cooking_for` 은 조리 레시피 전체를 선형으로 훑으며
`r.kind == kind && r.ingredient.test(input)` 를 검사한다.

## 측정

```
cargo test -p soulshale-game --profile release-fast --lib -- --ignored cooking_for_bench --nocapture
```

바닐라 26.3 데이터 팩을 실제로 로드한 `Recipes` 로 측정했다(합성 데이터 아님).

```
cooking recipes: 116
 own ingredient (116 inputs): median 31.6 ns/lookup, best 31.0 ns, worst 32.6 ns
      no recipe (1 inputs): median 65.7 ns/lookup, best 58.6 ns, worst 108.3 ns
```

| 경우 | 의미 | 중앙값 |
|---|---|---:|
| `own ingredient` | 작동 중인 화로: 자기 재료를 넣고 조리 중. 116개 레시피 각각의 위치에 걸린다 | **31.6 ns** |
| `no recipe` | 조리할 수 없는 재료가 들어 있어 목록 전체를 훑는다 | **65.7 ns** |

### 왜 이렇게 빠른가

- 조리 레시피가 **116개**뿐이다(제작 1 266개, 석재 300개 이상과 비교).
- `Ingredient` 는 `Box<[u16]>` 이고 `test` 는 **이진 탐색**이다.
  선형 탐색 안의 이진 탐색이라 항목당 비용이 매우 작다.
- `kind` 비교가 `u8` 한 번이라 대부분 항목이 `ingredient.test` 전에 탈락한다.
- 평균 일치 위치가 목록의 절반쯤이라 116 × 0.55 ns ≈ 31.6 ns 가 나온다.

## 화로 배열에서의 비용

| 화로 수 | 작동 중 (31.6 ns) | 멈춘 화로 (65.7 ns) |
|---:|---:|---:|
| 100 | 3.2 µs/틱 (0.016%) | 6.6 µs/틱 (0.033%) |
| 1 000 | 32 µs/틱 (0.16%) | 66 µs/틱 (0.33%) |
| 10 000 | 316 µs/틱 (1.6%) | 657 µs/틱 (3.3%) |

기준은 20 ms 틱. **1 000대 화로에서도 틱의 0.16%**다.

## 결정: 최적화하지 않는다

`(kind, item id) → 첫 레시피 인덱스` 해시 인덱스를 만들면 31.6 ns 가 10~20 ns 가 된다.
**1 000대 화로에서 20 µs 를 아끼는 것**이고, 이는 측정 잡음보다 작다.

대신 지불하는 비용:

- `Recipes::cooking` 은 **`pub` 필드**다. `add()` 만이 아니라 외부에서 직접 `push` 할 수 있다.
  인덱스가 어긋나면 **조리 결과가 틀린다**(게임플레이 버그).
  `worklog/04` 에서 `nav.path` 후킹 누락 위험 때문에 후보를 기각한 것과 같은 종류의 위험이다.
- `Recipes::default()` 와 `add()` 경로 모두에서 인덱스를 유지해야 한다.
- 인덱스 일치 검증을 위한 추가 시험이 필요하다.

**측정된 이득이 구조적 위험을 정당화하지 못한다.** `worklog/04` 와 같은 판단이다.

## 감사가 지목한 경로(`take_experience` / `award_experience`)는 더 아니다

`recipes.cooking.iter().find(|r| r.id == id)` — 이 경로는 **이벤트 기반**이다.
결과를 꺼내거나 화로가 부서질 때만 실행된다.

게다가 `recipes_used` 는 `setRecipeUsed` 가 `find` 후 없으면 `push` 하므로
**사용한 서로 다른 레시피 수만큼만** 쌓인다. 상한은 조리 레시피 수인 116이다.
최악의 경우에도 116 × 116 = 13 456번의 문자열 비교, 한 번, 결과를 꺼낼 때.

**이 경로도 측정하지 않았다.** 구조적 상한으로 충분하다고 판단했다.

## 남긴 것

- `cooking_for_bench` (`#[ignore]`) 를 남긴다. 나중에 레시피 수가 크게 늘거나
  화로 배열 규모가 달라지면 같은 명령으로 다시 판단할 수 있다.
- `Recipes::cooking` 은 "id 순서"로 정렬되어 있으므로
  `take_experience` / `award_experience` 의 `find` 는 **이진 탐색으로 바꿀 수 있다.**
  이득이 작아 하지 않았지만, 위험이 거의 없는 변경이므로 필요해지면 우선 후보가 된다.

## 미검증

- 실제 서버에서 화로 배열을 돌려 틱 시간을 재지 않았다. 위 표는
  **마이크로 벤치마크 × 화로 수**로 계산한 값이다.
- `campfire.rs` 도 같은 `cooking_for` 를 쓴다(`campfire.rs:118, 215`).
  모닥불 배열의 비용은 따로 재지 않았다.
- 플러그인이 조리 레시피를 추가하는 경우 `cooking` 이 116개보다 커질 수 있다.
  그때의 비용은 측정하지 않았다.
