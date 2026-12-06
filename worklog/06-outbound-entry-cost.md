# 06 — 아웃바운드 큐: 바이트 한도가 큐 항목 수를 세지 않던 문제

날짜: 2026-12-05
대상: `crates/soulshale-net/src/outbound.rs`, `crates/soulshale-net/src/config.rs`

## 목적

감사(보안·안정성 #6)에서 `Outbound` 의 한도(`max_outbound_bytes`, 기본 8 MiB)가
**페이로드 바이트만 세고 큐에 쌓인 메시지 수를 세지 않는** 것을 찾았다.
연결 하나가 읽지 않는 클라이언트에게 메모리를 무한정 붙잡힐 수 있는지 확인하고,
실제 재현 시험으로 고정한 뒤 수정한다.

## 기존 구현의 문제

`Outbound::push` 는 `queued` 원자 카운터에 페이로드 길이만 더하고,
`Out::queued()` 는 제어 메시지(`State`, `Player`, `Wake`, `Compression`, `Encryption`,
`Adapter`, `Close`)에 **0**을 돌려준다.

```rust
fn queued(&self) -> usize {
    match self {
        Out::Body(body) | Out::Untapped(body) => body.len(),
        Out::Shared(packet) => packet.len(),
        Out::Batch(frames, ..) => frames.len(),
        _ => 0,                      // 제어 메시지는 0바이트
    }
}
```

큐는 `tokio::sync::mpsc::unbounded_channel` 이므로 **항목 수에는 상한이 없다.**
따라서 클라이언트가 소켓을 읽지 않아 라이터가 멈춘 동안 서버가 작은 메시지를
계속 넣으면, 한도 안에서 실제 메모리는 페이로드의 수십 배가 된다.

### 실제 비용

| 항목 | 바이트 |
|---|---:|
| `size_of::<Out>()` (측정) | 64 |
| 채널 블록의 다음 슬롯 링크 | 8 |
| 버퍼 할당자의 반올림 | 32 |
| **합계 `ENTRY_COST`** | **104** |

빈 본문 하나는 **0바이트로 계산되지만 실제로는 104바이트 이상**을 차지한다.
8 MiB 한도에서 빈 메시지는 한도에 닿지 않으므로 **무한히** 쌓인다.

## 재현 시험 (결함 고정)

`outbound::tests::tiny_messages_are_limited_by_what_they_cost`
— 한도 64 KiB connections에 빈 본문을 계속 넣는다.

수정 전(변이) 결과:

```
thread 'outbound::tests::tiny_messages_are_limited_by_what_they_cost' panicked at
  crates\soulshale-net\src\outbound.rs:1265:9:
65536 empty messages were queued without reaching the limit of 65536
```

**빈 메시지 65 536개가 한도에 한 번도 닿지 않고 통과했다.**
루프를 64 KiB로 제한했기 때문에 멈춘 것이지, 한도가 막은 것이 아니다.

## 구현한 변경

메시지마다 페이로드에 **항목 유지 비용**을 더해 계산한다. 한도의 의미가
"페이로드 바이트"에서 "잡고 있는 메모리에 가까운 값"으로 바뀐다.

```rust
const ENTRY_COST: usize = size_of::<Out>() + 8 + 32;

fn queued(&self) -> usize {
    let payload = match self { /* 이전과 같음 */ };
    payload.saturating_add(ENTRY_COST)
}
```

대칭성을 맞춰야 하므로 다음을 함께 고쳤다.

- `push(msg, more)`: `more` 는 메시지 자신 besides 큐에 넣는 것(`Urgent` 본문)만 받는다.
  `send`/`send_body`/`send_batch`/`send_shared`/`control` 은 0을 넘긴다.
- `send_untapped` 의 긴급 경로: `Out::Wake` + 본문 길이 → 그대로 `more` 로 전달.
- `close()`: `Out::Close` 도 `ENTRY_COST` 만큼 더한다. 라이터가 `Out::Close` 를
  받았을 때 `queued()` 만큼 빼므로, 이래야 카운트가 0으로 돌아온다.
  (더하지 않으면 `fetch_sub` 이 언더플로로 감긴다.)
- `tcp_writer` / `virtual_writer`: `early`(Urgent) 본문을 뺄 때도 `ENTRY_COST` 를 함께 뺀다.

`config.rs` 의 `max_outbound_bytes` 문서를 새 의미에 맞게 고쳤다.

### 동작 변경

- **게임 동작 변경 없음.** 큐에 넣는 순서·내용·패킷은 그대로다.
- **한도에 닿는 시점이 바뀐다.** 작은 패킷을 아주 많이 쌓는 연결은 이전보다 일찍 끊긴다.
  이것이 이 수정의 목적이다(같은 작업을 더 빨리 하는 최적화가 아니라 자원 고갈 차단).
- 큰 청크 위주인 정상 트래픽에는 영향이 거의 없다.
  8 MiB 를 항목 100개쯤으로 채우면 추가 비용은 10 KiB 정도다.

## 검증

### 신규 시험 3개

```
test outbound::tests::a_message_counts_for_what_it_costs_to_hold ... ok
test outbound::tests::tiny_messages_are_limited_by_what_they_cost ... ok
test outbound::tests::the_count_is_zero_once_the_writer_took_everything ... ok
```

- `a_message_counts_for_what_it_costs_to_hold`: `ENTRY_COST >= size_of::<Out>() + 8`,
  그리고 `Body`/`Untapped`/제어 메시지의 `queued()` 값.
- `tiny_messages_are_limited_by_what_they_cost`: 한도 64 KiB 에서
  빈 메시지는 `limit / ENTRY_COST` = **630개**에서 끊긴다. 넘친 메시지와 종료 메시지
  때문에 카운터는 `limit + 2 * ENTRY_COST` 를 넘지 않는다.
- `the_count_is_zero_once_the_writer_took_everything`: 본문·공유 패킷·배치·Untapped·
  제어 메시지·종료를 섞어 `virtual_writer` 로 흘린 뒤 카운터가 정확히 0으로 돌아오는지.
  `is_congested` 와 한도가 드리프트하지 않음을 지키는 회귀 시험이다.

`soulshale-net --lib` 전체: **30 passed, 0 failed** (기존 27 + 신규 3).

### 변이 시험

| 변이 | 검출 |
|---|---|
| `queued()` 에서 `ENTRY_COST` 제거 (원래 코드) | **검출** — `a_message_counts_for_what_it_costs_to_hold` 실패, `tiny_messages_are_limited_by_what_they_cost` 가 "65536 empty messages were queued without reaching the limit" 로 실패 |

`the_count_is_zero_once_the_writer_took_everything` 는 이 변이에서 **통과한다.**
원래 코드도 대칭이 맞았기 때문이다(제어 메시지가 0바이트로 더하고 0바이트로 빠진다).
이 시험은 결함 검출기가 아니라 새 회계의 회귀 방지다.

### 린트

`cargo clippy -p soulshale-net --all-targets` — `outbound.rs` 에 남은 경고는
기존 코드의 두 곳뿐이다(592행 `match` 단일 패턴, 1112/1114행 `frames`/`framed` 이름).
신규 코드에서 `arithmetic_side_effects` 오류 3건이 나와 `saturating_add` 로 고쳤다.

## 한계와 남은 문제

- **`ENTRY_COST` 의 104바이트는 근사다.** 실제 할당자 반올림(32바이트로 잡음)과
  tokio 블록 헤더의 안분은 측정하지 않고 추정한 값이다.
  **실제 프로세스 메모리를 재서 104바이트가 맞는지 검증하지 않았다.**
  다만 0바이트로 계산하던 것보다 엄격한 쪽으로만 움직이므로 안전 방향이다.
- **엔드투엔드 미측정.** 실제 서버에서 느린 클라이언트를 붙여 한도 도달 시점과
  메모리를 측정하지 않았다. 마이크로 시험만 확보했다.
- `Out::Close` 를 직접 `tx.send` 로 넣는 경로(`close()`)는 이제 비용을 더하지만,
  `push` 가 한도를 넘겨 `close()` 를 부르면 넘친 메시지 비용 + 종료 비용이 함께 남는다.
  연결이 죽는 순간이라 무해하지만 카운터가 한도를 `2 * ENTRY_COST` 넘길 수 있다(시험에 반영).

## 출처·라이선스

- 외부 코드 이식 없음. `ENTRY_COST` 는 `size_of::<Out>()` 에서 계산한다.
