# 08 — 플러그인 ABI: 정렬되지 않은 테이블과 오버플로하는 stride

날짜: 2026-12-05
대상: `crates/soulshale-plugin-host/src/generator.rs`, `crates/soulshale-plugin-host/src/commands.rs`

## 먼저: 이 영역은 보안 경계가 아니다

감사(보안·안정성 #5)는 세 지점을 지적했다.

1. `generator.rs:36-63` `read_table` — 플러그인이 선언한 테이블 크기를 그대로 믿는다.
2. `v2/slots.rs:258-281` `gen_chunks` — `byte_add(i * stride)`.
3. `commands.rs:137` `copy_nodes` — `byte_add(i * spec.stride)`.

**네이티브 플러그인은 서버 프로세스 안에서 돈다.** 메모리를 읽고 쓰고, 임의 함수를 부르고,
스레드를 만들 수 있다. 플러그인이 자기 메모리에 대해 거짓말을 하는 것은
권한 상승이 아니라 **플러그인 작성자의 실수**다. 따라서 이 작업의 가치는
"악의적 플러그인 차단"이 아니라 **버그가 있는 플러그인이 호스트를 정의되지 않은 동작으로
끌어가지 않게 하는 것**이다.

## 지점별 확인

### `v2/slots.rs` `gen_chunks` — 문제 없음

`count` 와 `stride` 는 **호스트가** 넘긴다(`records.len()`, `size_of::<abi::GenChunk>()`).
플러그인 입력이 아니므로 손대지 않았다.

### `read_table` — 정렬 검사가 빠져 있었다

```rust
let size = unsafe { table.cast::<u32>().read() } as usize;
if size >= size_of::<abi::ChunkGeneratorProvider>() {
    return Some(unsafe { *table });   // 정렬을 요구한다
}
```

`ptr::read` 와 `*table` 는 **포인터가 레코드 정렬에 맞을 것을 요구한다.**
다른 타깃용으로 빌드된 플러그인, 구조체를 직접 채워 넣는 플러그인,
`#pragma pack` 을 쓴 플러그인은 이 정렬을 만족하지 않을 수 있다.
지금까지는 그런 포인터를 그대로 읽었다.

`size` 를 플러그인이 선언하는 문제는 **고치지 않았다.** 호스트가 플러그인의 할당 크기를
알 방법이 없고, 알 수 있다 해도 네이티브 플러그인은 이미 모든 메모리에 접근할 수 있다.
`size` 가 `offset_of!(steps)` 보다 작으면 거부하고, 크면 `*table` 을 읽는 현재 계약이
ABI 문서에 적혀 있으며 그대로 유지한다.

부분 읽기 분기가 `size` 안쪽만 읽는지는 확인했다:
`size`(0..4), `data_version`(4..8), `user`(8..16), `create`(16..24),
`generate`(24..32), `destroy`(32..40) — 모두 `offset_of!(steps)` = 40 이하에서 끝난다. ✓

### `copy_nodes` — `i * spec.stride` 가 오버플로할 수 있었다

`spec.stride` 는 `usize`, `spec.count` 는 `1..=4096` 으로만 검증된다.
`stride` 에 상한이 없어 `count * stride` 가 오버플로한다.
릴리스 빌드에서 `i * stride` 는 조용히 감기고, `byte_add` 는 엉뚱한 주소를 읽는다.

## 구현한 변경

### `read_table`: 정렬되지 않은 테이블을 거부

```rust
// A table the plugin built for another target may not be aligned the way this record is;
// reading it anyway is undefined behaviour, so it is refused.
if table.is_null() || !table.is_aligned() {
    return None;
}
```

`None` 은 호출자(`v1/lifecycle.rs`)에서 `status::INVALID_ARGUMENT` 이 된다.
플러그인은 "테이블을 등록할 수 없다"는 명확한 오류를 받는다.

### `copy_nodes`: 오프셋이 포인터 산술로 표현 가능한지 확인

```rust
let span = spec
    .count
    .checked_mul(spec.stride)
    .ok_or("command node records are too far apart")?;
if span > isize::MAX as usize {
    return Err("command node records are too far apart".into());
}
(0..spec.count)
    .map(|i| {
        let at = i.checked_mul(spec.stride)
            .ok_or("command node records are too far apart")?;
        // SAFETY: ... and `at` is below the span checked above.
        let raw = unsafe { &*spec.nodes.byte_add(at) };
        copy_node(i, raw)
    })
    .collect()
```

`byte_add` 는 오프셋이 `isize::MAX` 를 넘으면 정의되지 않은 동작이므로 그 경계를 명시했다.

## 검증

### 신규 시험 2개

```
test commands::tests::a_stride_that_overflows_is_refused ... ok
test generator::tests::a_misaligned_table_is_refused_and_the_rest_is_read ... ok
```

- `a_stride_that_overflows_is_refused` — 정상 stride 로 노드 2개(루트 리터럴 + 인자)가
  그대로 복사되는 것을 확인하고, `stride = usize::MAX`(곱셈 오버플로),
  `stride = 1`(레코드보다 작음), `stride = isize::MAX`(범위가 `isize::MAX` 초과)가
  모두 거부되는 것을 확인한다.
- `a_misaligned_table_is_refused_and_the_rest_is_read` — null, 정렬된 이 ABI 테이블,
  ABI 1.17 이전 크기 테이블(부분 읽기), 그보다 작은 테이블을 모두 확인한다.

`soulshale-plugin-host --lib` 전체: **17 passed, 0 failed** (기존 15 + 신규 2).

### 변이 시험

| 변이 | 검출 |
|---|---|
| `read_table` 에서 `!table.is_aligned()` 제거 | **검출** — `misaligned pointer dereference: address must be a multiple of 0x8 but is 0xd77d4ff0d1`, **non-unwinding panic 으로 프로세스 중단** |
| `copy_nodes` 에서 범위·오버플로 검사 제거 | **검출** — 같은 misalignment 중단 (`commands.rs:137`) |

두 경우 모두 **디버그 빌드에서는 프로세스 전체가 죽는다.** 릴리스 빌드에는 이 검사가
없으므로 조용한 정의되지 않은 동작이 된다. 즉 정렬 검사는 디버그에서 즉시 드러나는
문제를 릴리스에서도 명확한 오류로 바꾼다.

### 시험을 쓰면서 배운 것

처음에는 전부 0인 바이트 배열을 테이블로 썼다. `read_table` 이 `Some` 을 돌려줘야 하는데
`None` 이 나왔다. 원인은 **`Option<ChunkGeneratorProvider>` 가 널 포인터 틈을 쓴다는 것**이었다.
레코드의 `user` / `create` / `generate` / `destroy` 중 하나가 널이면 `Option` 전체가 `None` 으로
읽힌다. 그래서 시험은 실제 함수 포인터를 넣은 레코드를 쓴다.
**이 저장소의 ABI 레코드를 전부 0으로 만드는 시험은 `Option` 으로 감싸는 순간 의미가 없어진다.**

## 한계와 남은 문제

- **플러그인이 선언한 `size` 는 여전히 믿는다.** 호스트가 검증할 방법이 없다.
- **네이티브 플러그인은 신뢰 경계가 아니다.** 이 수정은 악의적 플러그인을 막지 못한다.
  플러그인 격리(별도 프로세스, WASM 샌드박스)는 이 저장소의 설계 범위 밖이다.
- **실제 플러그인으로 검증하지 않았다.** 정렬된 정상 테이블 경로와 정렬되지 않은
  거부 경로만 단위 시험으로 확인했다.
- `v2/slots.rs` 의 `gen_chunks` 는 호스트가 넘긴 값만 쓰므로 손대지 않았다.
  **이 판단은 코드 리딩에 근거한 것이며 시험으로 확인하지 않았다.**

## 출처·라이선스

- 외부 코드 이식 없음. `ptr::is_aligned` 와 `checked_mul` 은 표준 라이브러리다.
