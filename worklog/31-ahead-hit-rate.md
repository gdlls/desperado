# worklog/31 — 미리 계산한 답은 100 % 쓰인다. 그런데도 단계는 느려진다

날짜: 2026-12-07
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §6(핵심 시뮬레이션 아키텍처·멀티코어 확장성), §7(전체 실행 경로), §10(성능 검증)
이전 문서: `worklog/30`(병렬 귀속의 정정과 미리 계산 경로 A/B)

---

## 0. 이 문서의 성격

`worklog/30` §6.3 은 두 가능성을 남겼다.

1. 미리 계산한 답이 거의 다 폐기되어 직렬 작업이 그대로 남는다(그러면 미리 계산이 순수한 추가 비용).
2. 답은 쓰이지만 단계의 나머지 직렬 작업이 워낙 커서 묻힌다.

이 문서는 그 질문에 **계측으로 답한다.** 답은 **(2)도 (1)도 아닌 제3의 것**이다: 답은 100 % 쓰이고,
작업은 완전히 이동되지만, **같은 작업이 8스레드에서 훨씬 많은 스레드 시간을 쓴다.**

---

## 1. 추가한 계측

| 위치 | 카운터 | 의미 |
|---|---|---|
| `player/movement.rs` `Movement::collide_ahead` | `AHEAD_WORKED_OUT` | 미리 계산한 충돌 수 |
| `player/movement.rs` 충돌 처리 지점 | `AHEAD_TAKEN` / `AHEAD_STALE` / `AHEAD_ABSENT` | 답을 가져간 수 / 폐기되어 다시 계산한 수 / 답이 아예 없던 수 |
| `survival/inside.rs` `WalkAhead::start` | `WALK_WORKED_OUT` | 미리 계산한 블록 걷기 수 |
| `survival/inside.rs` `WalkAhead::get` | `WALK_TAKEN` / `WALK_STALE` | 가져간 수 / 폐기된 수 |

`ahead_stats()`(`soulshale_game::player`)와 `walk_ahead_stats()`(`soulshale_game::survival::inside`)로
읽고, `scale_bench_sweep` 가 한 줄씩 출력한다.

계측 비용: 처리 지점마다 원자적 가산 1회. 틱당 약 660회(219 + 440 + 2)이며, 8스레드가 같은 캐시
줄을 두드리므로 **이 문서의 벽 시간은 계측 전과 비교할 수 없다.** 명중률만 읽는다.

---

## 2. 결과 — 200p / 200m, `TICKS=200`, `WARMUP=20`

### 2.1 helpers 0

```
ahead:   0.0 collisions/tick worked out ahead, 0.0 taken (0.0 %), 0.0 worked out again,
       221.0 with no answer ahead
walks:   0.0 walks/tick worked out ahead, 0.0 taken (0.0 %), 0.0 walked again
```

`works_ahead` 가 거짓이라 세 패스 모두 실행되지 않는다. 충돌 221개는 전부 직렬로 계산된다.

### 2.2 helpers 7

```
ahead: 219.0 collisions/tick worked out ahead, 219.0 taken (100.0 %), 2.0 worked out again,
         0.0 with no answer ahead
walks: 440.0 walks/tick worked out ahead, 440.0 taken (100.0 %), 0.0 walked again
```

| | 미리 계산 | 가져감 | 폐기 |
|---|---:|---:|---:|
| 충돌(`collide_ahead`) | 219.0 | **219.0 (100 %)** | 2.0 |
| 블록 걷기(`inside_ahead` + `players_inside_blocks`) | 440.0 | **440.0 (100 %)** | **0.0** |

**`worklog/30` §6.3 의 가능성 1(답이 폐기된다)은 배제된다.** 세 미리 계산 패스 모두 답이 한 번도
폐기되지 않는다(블록 걷기는 440개 중 0개 폐기). 작업량은 h0 과 h7 에서 같다 — 충돌 219 + 2 = 221.

---

## 3. 그런데 왜 단계는 느려지는가

`worklog/30` §3.1 의 단계별 표(프로파일러, 200p/200m):

| 단계 | parts h0 | parts h7 | wall h0 → h7 |
|---|---:|---:|---|
| network in (`collide_ahead`) | 0 | 0.271 | 0.241 → 0.257 (**+7 %**) |
| player ticks (`players_inside_blocks` + `inside_ahead`) | 0 | 0.161 | 0.512 → 0.577 (**+13 %**) |

작업이 완전히 이동했다면 병렬 파트 시간은 8스레드에 나뉘어 벽 시간에서 사라져야 한다. 측정값은
그렇지 않다. **h0 에서 `network in` 단계 전체가 0.241 ms 인데, h7 에서 그 단계의 병렬 파트만
0.271 ms 의 스레드 시간이다.** 이동된 부분은 그 단계의 일부(패킷 추출 + 충돌 219개)뿐이므로,
같은 작업이 8스레드에서 최소 수 배의 스레드 시간을 쓴다는 뜻이다.

### 3.1 헬퍼 수에 따른 파트 시간 (200p/200m, 프로파일러)

| helpers | network in parts | 파트 수 | 파트당 |
|---:|---:|---:|---:|
| 1 | 0.174 | 2 | 0.087 |
| 2 | 0.179 | 3 | 0.060 |
| 4 | 0.236 | 5 | 0.047 |
| 7 | 0.271 | 8 | 0.034 |

스레드 시간은 헬퍼 수와 함께 **늘어난다**(0.174 → 0.271). 작업량이 같다면 일정해야 한다.
파트당 비용은 줄어드니(0.087 → 0.034) "파트 수 × 고정 비용 + 작업량" 모형을 세우면
고정 비용이 파트당 약 16 µs, 실제 작업량이 약 0.14 ms 로 나온다.

다만 이 모형은 **h0 단계 벽 시간과 맞지 않는다.** 실제 작업량이 0.14 ms 라면 h7 의 직렬 나머지는
0.241 − 0.14 = 0.10 ms 정도여야 하고, 병렬 벽 시간 0.271/8 = 0.034 ms 를 더해 0.13 ms 가 될
것이다. 그러나 측정된 h7 벽 시간은 0.257 ms 다. **모형이 틀렸거나, 프로파일러의 단계 벽 시간에
h0/h7 사이에 다른 차이가 있다.** 어느 쪽인지 확인하지 못했다.

### 3.2 확인했다가 기각한 가설

**블록 읽기의 티켓 스탬프 경합.** `impl Blocks for Level`(`mob/physics.rs:135`)은
`Chunks::block`/`Chunks::blocks_in` 을 쓰고, 이는 `full_block::<true>` → `lookup::<true>` →
`Holders::stamp` 로 이어진다. 200명이 약 10개 청크에 몰려 있어 8스레드가 같은 `Holder` 의
`read.0` 을 두드리는 것이라 의심했다.

**기각.** `Holders::stamp`(`chunks/holders.rs:173`)은

```rust
if holder.read.0.load(Ordering::Relaxed) != self.purge {
    holder.read.0.store(self.purge, Ordering::Relaxed);
}
```

이고 `purge` 는 `next_purge()` 에서만 바뀐다. 한 퍼지 안에서는 첫 스탬프 이후 **load 만** 하므로
쓰기 경합이 없다. 블록 읽기 경로(`full_block` → 스레드 로컬 섹션 캐시 → `FxHashMap` 읽기 → 섹션
포인터)에는 락도 공유 쓰기도 없다.

따라서 스레드 시간 팽창의 **원인은 확인되지 않았다.**

---

## 4. 판정

| 질문 | 답 |
|---|---|
| 미리 계산한 답이 폐기되는가 | **아니오.** 충돌 219/219, 블록 걷기 440/440 사용 |
| 작업이 중복되는가 | **아니오.** h0 = h7 = 충돌 221개 |
| 미리 계산 패스가 이득인가 | **벽 시간으로는 아니오.** network in +7 %, player ticks +13 % |
| 왜인가 | **모른다.** 스레드 시간은 헬퍼 수와 함께 늘고(0.174 → 0.271), 블록 읽기 경합은 기각됐다 |

`worklog/30` §6.2 의 결론(기본값을 바꾸지 않는다)은 **유지된다.** 다만 근거가 달라졌다: 이제
"답이 폐기되어 순수한 추가 비용"이라는 설명은 **틀린 것**으로 확인됐고, 미해결된 것은
"왜 같은 작업이 8스레드에서 더 많은 스레드 시간을 쓰는가"이다.

`AHEAD_MIN_PLAYERS` 는 바꾸지 않는다. 이 문서는 어떤 기본값도 바꾸지 않는다.

---

## 5. 다음 작업

1. **`collide_ahead` 파트 본문의 시간 분해.** 플레이어별 `take_ahead` 시간을 재고, 패킷 추출과
   충돌 계산 중 무엇이 느려지는지 가린다. 스레드별 누적과 최댓값을 함께 본다.
2. **파트 수가 스레드 시간에 미치는 영향 분리.** `AHEAD_PART`(8) 을 늘려 파트 수를 줄이고
   스레드 시간이 줄어드는지 본다. §3.1 의 "파트당 고정 비용 약 16 µs" 가정이 맞다면 파트 수를
   줄일수록 스레드 시간이 줄어든다.
3. **샘플링 프로파일러.** 이 기계에는 없다. `perf`/`VTune` 없이 원인에 접근하기 어렵다면
   마이크로 벤치마크로 `take_ahead` 를 단독 재현한다.
4. `worklog/30` §8.2 의 나머지 항목은 그대로 유효하다: `deliver` 측정 경로, `FanOut` 의
   `jobs > 1` 시나리오.

---

## 6. 회귀 검증

| 검사 | 결과 |
|---|---|
| `cargo check --workspace --all-targets` | **EXIT 0** |
| `cargo test -p soulshale-game --lib` | **577 passed, 0 failed, 11 ignored** |
| `cargo test -p soulshale-test --lib --no-fail-fast` | **10 passed, 0 failed** |
| `cargo test -p soulshale-server --lib` | **120 passed, 0 failed** |
| `cargo test -p soulshale-test --profile release-fast --test parity --no-run` | **EXIT 0** |
| `parity --nocapture fast_scenarios` (545개) | **통과** (130.45 s) |
| `scale_bench_sweep` 상태 해시 | h0 = h7 = `4072363763513fbe` |

parity 누적: 15회 중 1회 실패, 이후 14회 재현 없음. 원인은 여전히 모른다(`worklog/30` §7.1).

`movement.rs` 의 충돌 처리 지점은 `match ctx.ahead` 로 바뀌었지만 결과는 같다:
`Some(ahead)` 이고 `answer()` 가 `Some` 이면 그 답을, 아니면 `input.collide(blocks)` 를 쓴다.
`soulshale-game` 의 `moves_worked_out_ahead_handle_like_serial_ones` 시험이 이 경로를 덮는다.

---

## 7. 재현 명령

```powershell
$env:CARGO_TARGET_DIR='C:\soulshale-target'
$env:SOULSHALE_NO_AUTO_CLEAN='1'
$env:RUSTUP_TOOLCHAIN='1.99.0-x86_64-pc-windows-msvc'
$m='C:\Users\ghdrl\Documents\코딩\Desperado\soulshale\Cargo.toml'

cargo test --manifest-path $m -p soulshale-test --profile release-fast --test scale_bench --no-run

$plain='C:\soulshale-target\release-fast\deps\scale_bench-5f2edc78b44d185e.exe'
$env:TICKS='200'; $env:WARMUP='20'; $env:PLAYERS='200'; $env:MOBS='200'
$env:SOULSHALE_BENCH_SPLIT_BATCHES=''; $env:HELPERS='0,7'
& $plain --ignored --nocapture --exact scale_bench_sweep
```

---

## 8. 변경한 파일

| 파일 | 변경 |
|---|---|
| `crates/soulshale-game/src/player/movement.rs` | `ahead_stats()` + 충돌 처리 지점의 `match` |
| `crates/soulshale-game/src/player/mod.rs` | `ahead_stats` 재-export |
| `crates/soulshale-game/src/survival/inside.rs` | `walk_ahead_stats()` + `WalkAhead::start`/`get` 카운터 |
| `crates/soulshale-test/src/scale_bench.rs` | `ahead:` / `walks:` 줄 출력 |
| `worklog/31-ahead-hit-rate.md` | 이 문서 |
