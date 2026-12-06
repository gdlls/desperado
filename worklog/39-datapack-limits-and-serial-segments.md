# 39. 데이터팩 자원 상한 — 감사 B-A 구현, 그리고 틱 직렬 구간 분해

두 가지 일을 했다. 하나는 `worklog/34` §3.2 가 확정한 데이터팩 크기 상한 부재(감사 B-A)를
구현한 것이고, 다른 하나는 `worklog/38` 에서 남긴 "틱 벽 시간이 왜 줄지 않는가"를 직렬 구간
단위로 분해한 것이다.

## 1. 목적

목표 §13 의 작업 순서는 정확성·안정성을 성능 병목보다 먼저 둔다. `worklog/34` 의 감사 B 는
`worklog/35`~`38` 의 성능 작업 내내 손대지 않은 채 남아 있었다. 그중 A 항(데이터팩 파일당 크기
상한 없음)은 **확정된 결함**이고 운영자·플러그인 배포 경로로 도달하므로 이번에 구현했다.

## 2. 감사 B-A — 데이터팩 크기 상한

### 2.1 문제

`worklog/34` §3.2 의 지목:

- `loader.rs:257` — 레지스트리 JSON 을 `read_to_string` 으로 **크기 확인 없이** 통째로 읽는다.
  `compact_json` + `RawValue::from_string` 때문에 파일 1개당 3~4배 메모리를 쓴다.
- `loader.rs:540` — 태그 목록도 같은 패턴.
- `filter.rs:32` — `pack.mcmeta` 필터 섹션도 같은 패턴.
- 폴더 팩은 **바이트 상한이 전무**하다. `repository.rs` 의 `MAX_EXTRACTED = 1 GiB` 은 zip 팩에만
  적용되고, 폴더 팩은 `check_tree` 가 **파일 수만** 센다.

### 2.2 구현

**파일당 상한.** `repository.rs` 에 `read_bounded` 를 추가하고 세 호출부를 바꿨다.

```rust
pub(crate) const MAX_FILE_BYTES: u64 = 16 << 20;

pub(crate) fn read_bounded(path: &Path) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut text = String::new();
    file.take(MAX_FILE_BYTES.saturating_add(1)).read_to_string(&mut text)?;
    if text.len() as u64 > MAX_FILE_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("larger than {MAX_FILE_BYTES} bytes"),
        ));
    }
    Ok(text)
}
```

`take(MAX + 1)` 이므로 **상한을 넘는 파일은 끝까지 읽히지 않는다.** 할당량이 파일 크기에
비례하지 않는다.

**폴더 팩 바이트 상한.** `check_tree` 가 이제 파일 크기를 합산해 `MAX_PACK_BYTES`
(= `MAX_EXTRACTED` = 1 GiB, zip 팩과 같은 값) 를 넘으면 폴더 팩을 발견하지 않는다.
`discover` 는 월드 폴더 팩에 `validate = true` 로 호출하므로 이 검사가 실제로 돈다.

검사를 `check_tree_with(dir, max_files, max_bytes)` 로 분리해 시험이 실제 크기의 팩을 만들지
않고도 같은 로직을 탈 수 있게 했다.

### 2.3 상한값의 근거 — 바닐라 실측

`%LOCALAPPDATA%\soulshale\vanilla-data` 를 직접 쟀다.

| | 값 |
|---|---|
| `data/` 아래 파일 수 | 504 |
| `data/` 아래 총 바이트 | 1 258 962 (1.26 MB) |
| `data/` 아래 최대 파일 | 53 538 B (`worldgen/density_function/.../offset.json`) |
| 추출 디렉터리 전체 최대 파일 | 4 259 245 B (`block_states.json`, `data/` 밖) |

파일당 16 MiB 는 바닐라 `data/` 최대 파일의 **313배**, 추출 디렉터리 전체 최대 파일의 3.9배다.
폴더 팩 1 GiB 는 zip 팩의 기존 상한과 같은 값이다.

### 2.4 시험 (3개 추가, 8개 통과)

- `a_file_over_the_limit_is_refused` — 한계 아래 파일은 그대로 읽히고, 한계보다 1바이트 큰
  파일은 `InvalidData` 로 거부된다.
- `a_pack_folder_over_the_byte_limit_is_refused` — `check_tree_with` 에 1 MiB / 4096 B 한계를
  주입해 3000 B 파일 두 개가 4096 B 한계에서 거부되는지 확인한다. 실제 한계(`check_tree`)는
  이 작은 팩을 통과시킨다.
- `a_folder_pack_over_the_byte_limit_is_ignored` — **배선 확인.** `discover` 가 실제
  `MAX_PACK_BYTES` 를 적용해 1 GiB 넘는 폴더 팩을 무시하고 작은 팩은 발견한다. 파일은
  `File::set_len` 으로 늘리기만 하고 쓰지 않으므로 시험은 0.04 초에 끝난다.

### 2.5 변이 시험

| 변이 | 결과 |
|---|---|
| `read_bounded` 을 `fs::read_to_string` 으로 교체 | `a_file_over_the_limit_is_refused` **실패** (7 passed / 1 failed) |
| `check_tree_with` 의 바이트 합산 제거 | `a_pack_folder_over_the_byte_limit_is_refused`, `a_folder_pack_over_the_byte_limit_is_ignored` **둘 다 실패** (6 passed / 2 failed) |

두 변이 모두 되돌렸다.

### 2.6 알려진 동작 차이

**새로운 거부 경로가 생겼다.** 16 MiB 를 넘는 데이터팩 JSON 파일, 그리고 1 GiB 를 넘는 폴더
팩은 이제 로드되지 않는다. 바닐라 데이터는 §2.3 처럼 한계보다 훨씬 작으므로 바닐라 프로필에는
영향이 없다. **이 한계를 넘는 서드파티 데이터팩은 이전에는 로드되었고 이제 거부된다** —
이것이 이 변경의 유일한 동작 차이이며, 의도한 것이다.

## 3. 틱 직렬 구간 분해 — `worklog/38` 의 미해결 질문

`worklog/38` 은 웨이포인트 쌍 갱신의 병렬 CPU 를 6.4~13.7 % 줄였지만 **틱 벽 시간은 줄지
않았다.** 틱이 어디에 묶여 있는지 알기 위해 `player ticks` 와 `network out (flush)` 두 페이즈의
하위 구간 20개를 임시 타이머로 쟀다(계측은 측정 후 되돌렸다).

800p, 틱 스레드 직렬 벽 시간, ms/틱:

| 구간 | 200p | 800p | 배율 |
|---|---|---|---|
| **`survival.do_tick`** | 0.184 | **0.822–0.874** | 4.6× |
| **`waypoints`** | 0.041–0.046 | **0.523–0.624** | 13× |
| `progress` | 0.06–0.13 | 0.235–0.405 | ~3× |
| `tick_players` | 0.040 | 0.177–0.187 | 4.6× |
| `inside_blocks` | 0.027 | 0.073–0.080 | 2.8× |
| `presence` | 0.0024 | 0.0117 | 4.9× |
| `sleep` | 0.0015 | 0.0067 | 4.5× |
| `after_player_ticks` | 0.0013 | 0.0062 | 4.8× |
| `raids+portals` | 0.0012 | 0.0033 | 2.8× |
| `suggest+left` | 0.0006 | 0.0027 | 4.5× |
| `sink_flush` | — | 0.0018 | — |
| `poi+omen` | 0.0005 | 0.0019 | 3.8× |
| `move_loop` | 0.0016 | 0.0081 | 5.1× |
| 합계 | ~0.35 | **~1.91** | 5.5× |

### 3.1 읽을 수 있는 것

- **지배적인 단일 직렬 핫스팟은 없다.** 가장 큰 `do_tick` 도 800p 틱(약 9.9 ms)의 8.7 % 다.
- `do_tick` 은 바닐라의 플레이어별 `ServerPlayer.doTick` 이고 그 안에 병렬 `inside_ahead` 가
  들어 있다. 4.6배는 플레이어 수에 선형이다.
- `waypoints` 만 13배로 초선형이다. `worklog/38` 이 고친 것이 바로 이것이다.
- `progress` 는 틱이 진행되며 0.405 → 0.235 ms 로 줄어든다(발전 과제 기준이 자리 잡는 동안).

### 3.2 `worklog/38` 의 계측과 어긋나는 점

`worklog/38` §6.4 는 `Waypoints::tick` 의 `compute.parts` 벽 시간을 800p 에서 1.39–1.68 ms 로
쟀다. 이번 측정의 `waypoints` 구간 **전체**는 0.523–0.624 ms 다. 같은 정규화(월드당 호출당
평균)로 비교해도 3배 차이가 난다.

**이 차이를 설명하지 못했다.** 두 빌드의 엔진 코드는 같고(계측만 다르다), 틱 평균도
9.708 ms 대 9.882 ms 로 비슷했다. 병렬 영역의 벽 시간은 헬퍼 스레드가 비어 있는지에 따라
달라지므로 실행 간 산포가 클 수 있지만, 3배는 그 설명으로 부족하다.

**따라서 `worklog/38` §6.4 의 `parts` 벽 시간 수치는 신뢰하지 않는다.** 그 문서의 결론
(이차 항이 `compute.parts` 에 있다)은 `part_nanos` 라는 훨씬 안정적인 지표로 뒷받침되므로
유효하지만, 벽 시간 수치 자체는 다시 재야 한다.

## 4. 남은 문제

- 감사 B 의 **D 항(전역 인바운드 메모리 예산)** 은 결정만 하고 구현하지 않았다.
  `ByteBudget` 의 버스트가 `rate*8 + largest` 이고 `largest = MAX_UNCOMPRESSED = 8 MiB` 라
  기본 설정에서 연결당 16 MiB, `max_connections = 1024` 를 곱하면 전역 상한 없이 약 16 GiB 다.
  전역 상한은 **정상 트래픽을 거부할 수 있는 새 한계**이므로 기본값과 동작 차이를 정한 뒤에
  넣어야 한다.
- 감사 B 의 **B 항(연결 제한자 락 경합)** 은 여전히 미측정이다.
- 감사 B 의 **C 항(`container.rs` `Slot` i8 인코딩)** 은 도달 불가라 손대지 않는다.
- `do_tick` 내부는 들여다보지 않았다. 800p 에서 직렬 구간 중 최대(0.83 ms)이지만 바닐라의
  플레이어 틱 자체다.
- `worklog/38` §6.4 의 `parts` 벽 시간 수치는 §3.2 처럼 재측정이 필요하다.
- 웨이포인트 parity 커버리지는 여전히 2개 시나리오뿐이다.
- 바닐라 참조 측정(이슈 #8 의 남은 절반) 없음.

## 5. 검증

- `soulshale-datapack --lib` — **8 passed / 0 failed**.
- `cargo check --workspace --all-targets` — EXIT 0, 새 경고 0건.
- parity `fast_scenarios` — §5.1.
- `cargo xtask golden check`.

### 5.1 parity

parity 는 실제 바닐라 팩을 로드하는 종단 확인이다.

- `fast_scenarios` — 697 시나리오 ok, 136.03 s, EXIT 0. **parity 20회 연속 통과.**

바닐라 팩의 `data/` 트리는 1.26 MB 이고 최대 파일이 53.5 KB 이므로 새 상한(16 MiB / 1 GiB)에
한참 못 미친다. 즉 parity 가 통과했다는 것은 상한이 바닐라 로딩을 깨지 않았다는 뜻이다.

## 6. 변경 파일

- `crates/soulshale-datapack/src/repository.rs` — `MAX_FILE_BYTES`, `MAX_PACK_BYTES`,
  `read_bounded`, `check_tree_with`, 시험 3개.
- `crates/soulshale-datapack/src/loader.rs` — `read_bounded` 사용 (2곳).
- `crates/soulshale-datapack/src/filter.rs` — `read_bounded` 사용 (1곳).

직렬 구간 계측은 `world.rs` 와 `players/connection_tick.rs` 에 넣었다가 **되돌렸다.**
