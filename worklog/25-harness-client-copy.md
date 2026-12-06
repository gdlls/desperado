# 25. 측정 타당성 결함 2 — 하네스의 클라이언트 싱크가 틱 안에서 패킷마다 복사했다

날짜: 2026-12-06
대상: Desperado `0.1.0-beta.14`, Minecraft 26.3
목표 연결: §10(성능 검증 — 측정 타당성), §7(전체 실행 경로 — 할당), §6(병렬 효율)

---

## 0. 한 줄 요약

`worklog/17` 과 `worklog/24` 의 모든 틱 시간·할당 수치에는 **하네스의 인메모리 클라이언트가
패킷마다 만들던 복사본**이 들어 있었다. 실제 연결은 배치 전체를 큐에 한 항목으로 넣는다.
하네스를 실제 연결과 같은 동작으로 고쳤고, **이것은 서버 최적화가 아니라 측정 보정**이다.
보정 후 200명 밀집 시나리오의 틱 시간은 15–20 %, 할당 횟수는 84 %, 할당 바이트는 60 % 낮아진다.

---

## 1. 결함

`crates/soulshale-test/src/server_world.rs` 의 `Capture`(시나리오 플레이어의 인메모리 클라이언트)는
`PacketSink` 의 `send_body`·`send_shared` 만 구현하고 **`send_batch` 는 구현하지 않았다.**
그러면 트레이트 기본 구현이 쓰인다(`crates/soulshale-game/src/player/sink.rs:32-40`):

```rust
fn send_batch(&self, frames: Vec<u8>, threshold: Option<usize>, mark: BatchMark) -> bool {
    let mut open = true;
    let _ = for_each_body(&frames, threshold, |body| {
        open = self.send_body(body.to_vec());   // ← 패킷마다 복사 + Vec 할당
        Ok(open)
    });
    open
}
```

실제 네트워크 연결은 다르다(`crates/soulshale-net/src/outbound.rs:260-262`):

```rust
pub fn send_batch(&self, frames: Vec<u8>, threshold: Option<usize>, mark: BatchMark) -> bool {
    self.push(Out::Batch(frames, threshold, mark), 0)   // ← 한 항목, 복사 없음
}
```

`FanOut` 은 뷰어마다 배치를 **하나의 `Vec<u8>`** 로 만들어 `send_batch` 에 넘긴다
(`crates/soulshale-server/src/players.rs:299-313`). 하네스는 그 배치를 다시 패킷 단위로
쪼개며 복사했다. 200p/0m 은 틱당 10 853 패킷이므로 **틱마다 10 853 번의 할당과 233 KB 의
복사**가 서버 코드가 아닌 하네스에서 일어났다.

---

## 2. 수정

- `Capture` 에 `send_batch` 를 구현한다. 배치를 `Entry::Batch { frames, threshold }` 로
  **한 항목**만 저장한다(실제 연결과 같은 동작).
- `Capture::take()` 가 배치를 패킷으로 쪼갠다. 이 작업은 **틱 바깥**에서 일어난다
  (`scale_bench` 는 `step_timed()` 뒤에 `take_streams()` 를 부른다). 따라서 호출자가 보는
  패킷 목록·순서·바이트는 그대로이고, 틱 구간의 측정만 실제 연결과 같아진다.
- A/B 용 스위치 `SOULSHALE_BENCH_SPLIT_BATCHES=1` 을 둔다. 켜면 예전 동작(패킷마다 복사)을
  그대로 수행한다. **패리티·다른 시험에는 영향이 없다**(기본값은 새 동작).

---

## 3. 이 수정에서 내가 넣은 버그와 그 방지

`take()` 의 분할 콜백을 처음에 `Ok(false)` 로 썼다. `for_each_body` 는 콜백이 `false` 를
돌려주면 **멈춘다**("until `f` returns false"). 그래서 배치마다 첫 패킷만 남았다.

측정에서 바로 드러났다: 200p/0m 의 패킷 수가 **2 170 548 → 34 328** 으로 떨어졌다.
패킷 수·바이트는 이 작업의 불변식이라서 놓치지 않았다.

`Ok(true)` 로 고치고, 회귀 시험을 추가했다:

```
cargo test -p soulshale-test --lib a_batch_is_split   → 1 passed
```

`server_world::tests::a_batch_is_split_into_all_of_its_packets`: 패킷 3개짜리 배치 + 본문
1개가 4개 패킷으로 순서대로 돌아오는지 확인한다.

---

## 4. 검증

| 항목 | 결과 |
|---|---|
| `cargo test -p soulshale-test --lib` | 9 passed / 0 failed |
| `cargo test -p soulshale-test --test stream_identity -- --ignored` | 16명·64명 모두 직렬=병렬 스트림 동일, stale 변형은 다름(검사가 무효가 아님) |
| `cargo test -p soulshale-test --profile release-fast --test parity` (Fast 545) | **전부 ok, 실패 0, 142 s** |
| 상태 해시 (4 시나리오 × helpers 0/7) | 전부 동일 |
| 패킷 수·바이트 (4 시나리오 × helpers 0/7) | 전부 동일 (2 170 548 / 46 652 869 B, 3 205 876 / 56 423 615 B, 680 245 / 7 618 811 B, 18 289 / 164 697 B) |
| `cargo check --workspace --all-targets` | EXIT=0 |

---

## 5. 효과 — ABBA 4회 교대 (`scale_bench`, release-fast, helpers 0)

`SOULSHALE_BENCH_SPLIT_BATCHES` 로 두 동작을 한 바이너리에서 번갈아 측정했다.

### 200p / 0m

| 모드 | mean ms (4회) | p50 ms (4회) |
|---|---|---|
| split(예전) | 2.110 / 2.783 / 2.642 / 2.653 → 평균 **2.547** | 1.809 / 2.476 / 2.316 / 2.351 → 중앙값 **2.334** |
| batch(보정) | 1.827 / 2.114 / 2.015 / 2.232 → 평균 **2.047** | 1.556 / 1.795 / 1.782 / 1.838 → 중앙값 **1.789** |

mean **−19.6 %**, p50 **−23.4 %**. 범위는 일부 겹친다(split 최소 2.110 < batch 최대 2.232).

### 200p / 200m

| 모드 | mean ms (4회) | p50 ms (4회) |
|---|---|---|
| split(예전) | 3.677 / 3.809 / 4.987 / 4.869 → 평균 **4.336** | 3.474 / 3.531 / 4.714 / 4.648 → 중앙값 **4.090** |
| batch(보정) | 2.949 / 3.687 / 3.874 / 4.186 → 평균 **3.674** | 2.828 / 3.429 / 3.699 / 3.913 → 중앙값 **3.564** |

mean **−15.3 %**, p50 **−12.9 %**. 범위가 겹친다. 이 기계의 측정 산포가 커서 4회로는
분포 분리가 확정되지 않는다.

### 할당량 (단일 실행, 계수 바이너리)

| 시나리오 | 지표 | 예전 | 보정 | 변화 |
|---|---|---:|---:|---:|
| 200p / 0m | allocs/tick | 13 156 | **2 166** | −83.5 % |
| 200p / 0m | KiB/tick | 2 018.9 | **764.4** | −62.1 % |
| 200p / 200m | allocs/tick | 19 320 | **3 067** | −84.1 % |
| 200p / 200m | KiB/tick | 2 874.1 | **1 138.3** | −60.4 % |
| 32p / 1000m | allocs/tick | 4 754 | **1 296** | −72.7 % |
| 1p / 1000m | allocs/tick | 773 | **680** | −12.0 % |

플레이어가 많을수록 차이가 크다. 몹만 1000마리인 시나리오는 거의 그대로다 — 복사는
플레이어 수에 비례했기 때문이다.

---

## 6. 보정된 측정값

### 6.1 자원 (계수 바이너리, 200틱 + 워밍업 20, 단일 실행)

| 시나리오 | helpers | mean ms | allocs/tick | KiB/tick | reallocs/tick | CPU ms/tick | 코어 | 워킹 셋(최대) MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 200p / 0m | 0 | 1.624 | 2 166 | 764.4 | 628 | 2.031 | 1.25 | 95.6 (158.1) |
| 200p / 0m | 7 | 1.863 | 2 225 | 779.1 | 645 | 2.266 | 1.22 | 105.7 (166.4) |
| 200p / 200m | 0 | 3.971 | 3 067 | 1 138.3 | 1 409 | 3.281 | 0.83 | 106.2 (166.4) |
| 200p / 200m | 7 | 3.667 | 3 136 | 1 162.9 | 1 443 | 5.391 | 1.47 | 113.6 (176.5) |
| 32p / 1000m | 0 | 5.643 | 1 296 | 400.2 | 663 | 5.391 | 0.96 | 90.1 (99.5) |
| 32p / 1000m | 7 | 5.559 | 1 324 | 411.8 | 682 | 6.094 | 1.10 | 90.5 (106.1) |
| 1p / 1000m | 0 | 4.790 | 680 | 219.1 | 430 | 4.609 | 0.96 | 83.8 (90.4) |
| 1p / 1000m | 7 | 4.786 | 682 | 223.0 | 440 | 4.531 | 0.95 | 88.8 (98.8) |

### 6.2 틱 단계별 할당 (200p / 200m, helpers 0, 보정 후)

| 단계 | allocs/tick | KiB/tick | (보정 전) |
|---|---:|---:|---|
| overworld: entity tracking | 1 990.9 | 456.4 | 14 951 / 1 568.7 |
| overworld: network out (flush) | 1 143.8 | 370.9 | 4 322 / 857.8 |
| overworld: player actions | 412.9 | 98.6 | 1 288 / 207.8 |
| overworld: player ticks | 403.1 | 64.1 | 404 / 64.2 |
| overworld: chunk system | 147.8 | 49.6 | 134 / 44.0 |
| overworld: entities | 275.8 | 43.3 | 429 / 68.6 |
| overworld: mob spawning | 17.0 | 23.1 | 17 / 23.1 |

---

## 7. 이전 문서에 대한 정정

| 이전 주장 | 정정 |
|---|---|
| `worklog/24` "트래킹이 할당 바이트의 55 %, 횟수의 69 %" | 보정 후 **41 % / 46 %**(1 138 KiB 중 456 KiB, 4 310 allocs 중 1 991). 55 % 는 하네스 복사를 포함한 값이었다. |
| `worklog/24` "200p/200m 은 틱당 2.87 MiB 할당" | 서버 쪽은 **1.14 MiB**. 나머지 1.73 MiB 는 하네스 클라이언트 복사였다. |
| `worklog/17` 의 틱 시간·단계 배분·헬퍼 스윕 절대값 | 클라이언트 복사를 포함한다. 200p 시나리오에서 15–20 % 비관적. **재측정 필요**(§8). |
| `worklog/17` 의 패킷 수·바이트·패킷 종류 분포 | **유효**(불변식이며 변하지 않았다). |
| `worklog/11`–`15` 의 마이크로 벤치마크 | 하네스 싱크를 거치지 않으므로 영향 없음. |

**비율(배율) 주장 — 50.6×, 104×, 4.23×, 48.2× 등 — 은 이 결함과 무관하다.** 모두 하네스
클라이언트를 거치지 않는 경로의 A/B 다.

---

## 8. 남은 문제

1. **`worklog/17` 의 표를 보정된 싱크로 다시 측정해야 한다.** 틱 시간, 틱 단계 배분,
   헬퍼 스윕(−15.4 %), `waypoint-interval` 실험이 모두 클라이언트 복사를 포함한 값이다.
2. **helpers 0 에서 코어가 1.25(200p/0m) 인 이유를 규명하지 못했다.** 틱 스레드 하나뿐인데
   CPU 시간이 벽 시간보다 길다 → 백그라운드 스레드(청크·저장)가 틱 도중 CPU 를 쓰고 있을
   가능성이 높다. 계측하지 않았다.
3. **200p/200m helpers 0 의 코어가 0.83 인 이유**도 미규명이다(틱 스레드가 17 % blocked).
4. **남은 서버 쪽 할당 764 KiB/tick(200p/0m, 와이어 233 KB)** 의 지점:
   - `encode_update` 의 메시지당 `Vec<Arc<SharedPacket>>` + 패킷당 `Arc<SharedPacket>`(약 190 B)와
     본문 `Vec<u8>`.
   - `FanOut` 이 뷰어 배치를 `std::mem::take` 로 sink 에 넘기므로(`players.rs:306`) 다음 틱에
     뷰어마다 새 버퍼를 잡는다(`players.rs:252-255`).
5. 캐시 미스·메모리 대역폭·락 경합의 직접 측정은 여전히 없다(이 환경에 `perf` 없음).

---

## 9. 재현 명령

```powershell
$env:CARGO_TARGET_DIR='C:\soulshale-target'
$env:SOULSHALE_NO_AUTO_CLEAN='1'
cargo test -p soulshale-test --profile release-fast --test scale_bench --test scale_bench_res --no-run

# A/B: 한 바이너리에서 두 싱크 동작을 번갈아
$env:TICKS='200'; $env:WARMUP='20'; $env:HELPERS='0'; $env:PLAYERS='200'; $env:MOBS='0'
$env:SOULSHALE_BENCH_SPLIT_BATCHES='1'   # 예전 동작
& 'C:\soulshale-target\release-fast\deps\scale_bench-<hash>.exe' --ignored --nocapture --exact scale_bench_sweep
$env:SOULSHALE_BENCH_SPLIT_BATCHES=''    # 보정 동작

# 회귀
cargo test -p soulshale-test --lib
cargo test -p soulshale-test --test stream_identity -- --ignored
cargo test -p soulshale-test --profile release-fast --test parity -- --nocapture fast_scenarios
```
