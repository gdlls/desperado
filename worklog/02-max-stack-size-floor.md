# 02 — `max_stack_size <= 0`: 월드 스레드 크래시 루프와 무한 루프 차단

날짜: 2026-12-05
대상: `crates/soulshale-game/src/item.rs`, `inventory.rs`, `trading/mod.rs`

## 목적

저장된 NBT·플러그인·외부 월드에서 들어온 `max_stack_size` 가 **검증 없이** `i32` 로
그대로 반환되어, 값이 1 미만이면 두 곳에서 서버가 멈췄다.
기능 완성도·안정성 문제이며 성능과 무관하지만, **재시작해도 같은 월드에서 다시 재현되는
크래시 루프**라서 최우선으로 처리했다.

## 발견 경위

코드베이스 감사(신뢰할 수 없는 입력·자원 고갈·크래시 경로)에서
`item.rs` 의 `max_stack_size` 가 원시 VarInt 를 그대로 돌려주는 것을 확인했다.
명령 경로(`commands/items.rs`)와 크리에이티브 슬롯(`player/play/creative.rs`)은
값을 검증하지만, **NBT 디코드 경로**는 검증하지 않는다:

- `item_nbt.rs` (116–131, 174–194) — 저장된 아이템 데이터
- `trading/nbt.rs` (40–65) — 저장된 거래 데이터

## 재현된 결함 2건

### 1. 거래: 패닉 → `WorldCrashed` → 서버 전체 정지

`trading/mod.rs` `MerchantOffer::modified_cost_count`:

```rust
count.clamp(1, max)          // max < 1 이면 패닉
```

`clamp(min, max)` 는 `min > max` 에서 패닉한다.
`mob/fam/village/ai/running.rs` 가 **플레이어가 아이템을 든 채 주민 근처에 가면**
`cost_a()` 를 호출하므로, 플레이어 한 명이면 누구나 트리거할 수 있다.

패닉은 월드 스레드에서 일어나 `server.rs` 의 `catch_unwind` 가 `WorldCrashed` 로
바꾸고 **서버 전체가 정지**한다. 재시작하면 같은 월드·같은 아이템이 다시 로드되어
같은 크래시가 반복된다.

### 2. 인벤토리: 무한 루프 → 월드 스레드 100% CPU

`inventory.rs` `place_back_inner`:

```rust
let max = max_stack_size(stack);
while count > 0 {
    let take = (max - stack.count).min(count);   // max <= 0 이면 0 이하
    ...
    if !add(...) { break }                       // 그런데 add 가 false 를 돌려 루프가 안 끝남
}
```

`max <= 0` 이면 `split` 결과가 비어 `add` 가 `false` 를 돌려주지만 스택은 줄지 않아
**루프가 끝나지 않는다**. 월드 스레드가 100% CPU 를 먹고 워치독이 프로세스를 죽이며,
역시 재시작마다 반복된다.

## 구현한 변경

`item.rs` 의 `max_stack_size` 에서 하한만 1로 고정했다.

```rust
pub fn max_stack_size(stack: &ItemStack) -> i32 {
    if let Some(p) = stack.patch() {
        if let Some(v) = p.get(ids::MAX_STACK_SIZE).and_then(varint_value) {
            return v.max(1);
        }
        if p.is_removed(ids::MAX_STACK_SIZE) {
            return 1;
        }
    }
    i32::from(item_id(stack).info().max_stack_size).max(1)
}
```

근거는 Vanilla 의 컴포넌트 코덱이 `ExtraCodecs.intRange(1, 99)` 라는 점이다.
즉 **정상적인 아이템은 1 미만의 값을 가질 수 없다.** 1 미만은 전부 비정상 입력이며,
`is_removed` 분기가 이미 1을 돌려주므로 하한 1은 기존 동작과도 일치한다.

**동작 변경 없음(정상 입력에 대해).** 프로필·규칙 카탈로그 변경 없음.

### 상한 99를 적용하지 않은 이유

Vanilla 는 99 를 상한으로 강제하지만, 여기서는 적용하지 않았다.
플러그인이 99 초과를 설정한 경우의 동작을 바꾸지 않기 위해서다.
크래시·무한 루프는 하한만으로 모두 차단된다.
**남은 문제**: 99 초과는 여전히 Vanilla 와 다르다. 필요하면 별도 설정으로 추가한다.

## 검증

신규 회귀 시험 5개 (모두 통과):

- `item.rs::max_stack_size_never_goes_below_one`
  — `-1`, `0`, `i32::MIN` → 1, 그리고 `is_stackable() == false`.
    정상값 16 / 99 는 그대로, 기본값 64 유지.
- `inventory.rs::place_back_ends_with_a_hostile_max_stack_size`
- `inventory.rs::place_back_drops_a_hostile_stack_that_does_not_fit`
- `trading/mod.rs::modified_cost_count_survives_a_hostile_max_stack_size` — 결과 1
- `trading/mod.rs::modified_cost_count_is_capped_by_a_valid_max_stack_size` — 결과 2

```
running 24 tests
test inventory::tests::place_back_drops_a_hostile_stack_that_does_not_fit ... ok
test inventory::tests::place_back_ends_with_a_hostile_max_stack_size ... ok
test item::tests::max_stack_size_never_goes_below_one ... ok
test trading::tests::modified_cost_count_survives_a_hostile_max_stack_size ... ok
test trading::tests::modified_cost_count_is_capped_by_a_valid_max_stack_size ... ok
test result: ok. 21 passed; 0 failed; 3 ignored; 532 filtered out
```

`cargo test -p soulshale-game` 전체: **546 passed, 0 failed** (5 ignored).

## 성능

성능 변경이 아니다. `max(1)` 한 번뿐이며 핫패스에서 측정 가능한 차이가 없다.
측정하지 않았다.

## 한계와 남은 문제

- **NBT 디코드 시점 검증은 하지 않았다.** `max_stack_size` 를 읽는 쪽에서 하한을
  보장하는 방식이라, 같은 값을 다른 곳에서 직접 읽으면 여전히 0 이하가 나올 수 있다.
  근본 해결은 `item_nbt.rs` / `trading/nbt.rs` 의 디코드 시점에 `intRange(1, 99)` 를
  적용하는 것이다. 두 번째 단계로 남겨 둔다.
- **상한 99 미적용** (위 참조).
- `max_stack_size` 이외의 정수 컴포넌트(`max_damage` 등)는 같은 감사를 거치지 않았다.
  같은 부류의 결함이 다른 컴포넌트에 있을 수 있다. **미검증.**

## 출처·라이선스

- Vanilla 의 `ExtraCodecs.intRange(1, 99)` 는 공개된 게임 데이터 명세에서 확인한
  동작이며, Mojang 코드를 복제하지 않았다.
- 외부 코드 이식 없음.
