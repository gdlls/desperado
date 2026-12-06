# 07 — region 외부 청크: 헤더보다 먼저 옛 외부 파일을 덮어쓰던 문제

날짜: 2026-12-05
대상: `crates/soulshale-storage/src/region.rs`

## 목적

감사(보안·안정성 #4)에서 `RegionFile::write_record` 가
**외부 청크 파일(`c.<x>.<z>.mcc`)을 헤더 갱신보다 먼저 덮어쓴다**고 보고했다.
모듈 문서가 주장하는 불변식은 이렇다.

> Sectors a write replaces stay reserved until the next `sync`: until the new header is
> durable, the old record on disk must not be overwritten.

내부 레코드(리전 파일 안의 섹터)는 이 불변식을 지킨다. 옛 섹터는 `sync` 까지 예약 상태로
남아 있어 헤더가 날아가도 옛 버전이 읽힌다. **외부 파일 경로만 이 불변식을 어긴다.**
실제로 어떤 결과가 나오는지 장애 주입으로 확인하고, 고칠 수 있는 만큼 고친다.

## 기존 구현

```rust
let (id, body): (u8, &[u8]) = if needed > MAX_SECTORS {
    let tmp = external_path.with_extension("mcc.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, &external_path)?;      // ← 옛 외부 레코드를 여기서 덮어쓴다
    (id | EXTERNAL, &[])
} else {
    (id, data)
};
... 섹터 기록 ...
self.set_entry(index, offset)?;             // ← 헤더는 나중에
```

`parse` 는 외부 레코드에서 **헤더 섹터의 압축 id**와 **외부 파일의 바이트**를 짝지어
돌려준다. 헤더가 아직 옛 id를 가리키는데 파일이 새 바이트로 바뀌면 둘이 어긋난다.

## 재현 (장애 주입 시험)

`write_record` 에 `#[cfg(test)]` 전용 장애 지점을 넣었다(프로덕션 경로 변경 없음).

- `CrashPoint::BeforeHeader` — 섹터는 썼지만 헤더가 아직 옛 레코드를 가리키는 순간
- `CrashPoint::BeforeReplace` — 헤더는 새 레코드를 가리키지만 외부 파일이 아직 옛 것인 순간

`region::tests::a_crash_before_the_header_keeps_the_old_external_record`

1. 2 MiB 비압축 레코드(압축 `None`)를 청크 (3,4) 에 쓴다 → 외부 파일이 생긴다.
2. 2 MiB 비압축성 레코드(압축 `Lz4`)를 같은 청크에 쓰다가 헤더 직전에 멈춘다.
3. 파일을 다시 열어 읽는다.

**수정 전(변이) 결과:**

```
thread 'region::tests::a_crash_before_the_header_keeps_the_old_external_record' panicked at
  crates\soulshale-storage\src\region.rs:642:9:
the header points to the old record (2097152 bytes read, 2097152 expected)
```

`compression` 단정은 **통과**했다. 즉 헤더는 여전히 `None` 을 가리키는데
돌아온 바이트는 **새 LZ4 레코드**다. 읽는 쪽은 LZ4 바이트를 압축 없이 해석하게 된다.
**청크 하나가 조용히 깨진다.** 길이가 같아서 눈으로 봐서는 구별되지 않는다.

## 구현한 변경

**이미 있는 외부 파일은 헤더가 새 레코드를 가리킬 때까지 그대로 둔다.**
없던 파일은 먼저 만들어도 무방하다 — 헤더가 날아가면 리전 안의 옛 레코드가 그대로 읽히고
파일은 쓰이지 않은 채 남을 뿐이기 때문이다.

```rust
let external = needed > MAX_SECTORS;
let tmp = external_path.with_extension("mcc.tmp");
let replaces = external && external_path.exists();
if external {
    fs::write(&tmp, data)?;
    if !replaces {
        fs::rename(&tmp, &external_path)?;   // 새 파일: 먼저 놓는다
    }
}
... 섹터 기록 ...
self.set_entry(index, offset)?;              // 헤더
if replaces {
    fs::rename(&tmp, &external_path)?;       // 교체: 헤더 뒤에
} else if !external && external_path.exists() {
    fs::remove_file(external_path)?;
}
```

덧붙여:
- `write_at` / `set_entry` 실패 시 남은 `mcc.tmp` 를 지운다.
- `write_record` 의 문서에 외부 파일에 대한 규칙을 적었다.

### 왜 이 순서인가

| 옛 레코드 | 새 레코드 | 순서 | 헤더가 날아갔을 때 |
|---|---|---|---|
| 내부 | 내부 | (파일 없음) | 옛 섹터가 예약 상태로 남음 → **옛 버전** ✓ |
| 내부 | 외부 | 파일 먼저 | 옛 내부 레코드 + 쓰이지 않는 파일 → **옛 버전** ✓ |
| 외부 | 내부 | (파일 없음) | 옛 외부 파일은 헤더 뒤에 지움 → **옛 버전** ✓ |
| 외부 | 외부 | 헤더 먼저 | 옛 외부 파일 그대로 → **옛 버전** ✓ |

수정 전에는 마지막 두 경우 중 "외부 → 외부"에서 헤더가 날아가면
**옛 id + 새 바이트**가 남아 청크가 깨졌다.

## 검증

### 신규 시험 3개

```
test region::tests::a_crash_before_the_header_keeps_the_old_external_record ... ok
test region::tests::a_crash_before_the_replace_leaves_the_header_ahead_of_the_file ... ok
test region::tests::a_chunk_that_changes_between_region_and_external_file ... ok
```

- `a_crash_before_the_header_keeps_the_old_external_record` — 위 재현. 수정 후에는
  헤더가 가리키는 것이 정확히 옛 레코드다.
- `a_crash_before_the_replace_leaves_the_header_ahead_of_the_file` — **남는 창**을 고정한다.
  헤더가 새 레코드를 가리키는데 파일이 옛 것인 상태. 압축이 같으면 청크는 옛 레코드로
  읽힌다(쓰기 유실일 뿐, 깨지지 않는다). 잘린 쓰기가 남긴 `mcc.tmp` 는 다음 쓰기가
  덮어쓰고 rename 이 가져간다.
- `a_chunk_that_changes_between_region_and_external_file` — 리전 ↔ 외부 파일 전환 양쪽과,
  그 전환 도중 헤더 직전 장애에서 옛 리전 레코드가 살아남는 것을 확인한다.

`soulshale-storage --lib` 전체: **73 passed, 0 failed, 1 ignored** (기존 70 + 신규 3).

### 변이 시험

| 변이 | 검출 |
|---|---|
| `replaces` 를 항상 `false` (원래 순서) | **검출** — `a_crash_before_the_header_keeps_the_old_external_record` 실패("the header points to the old record"), `a_crash_before_the_replace_leaves_the_header_ahead_of_the_file` 실패("the old record, a lost write") |

### 린트

`region.rs` 에 남은 경고는 모두 기존 코드의 캐스트 경고다(43, 126, 183, 250, 251, 381,
445, 458, 493, 562, 578행). 신규 시험에서는 `manual_assert_eq` 와
`cast_possible_truncation` 을 사유와 함께 허용했다 — 2 MiB 벡터를 `assert_eq!` 로
출력하면 로그가 넘치기 때문이다.

## 남는 문제 (해결하지 못함)

**헤더는 새 레코드를 가리키는데 외부 파일은 아직 옛 것인 창이 남는다.**
압축 id 가 바뀌면 여기서 id 와 바이트가 어긋난다.

- 조건: (1) 압축 후 255 섹터(약 1 MiB)를 넘는 청크, (2) 외부 → 외부 교체,
  (3) 두 쓰기 사이에 압축 방식이 바뀜, (4) 헤더 기록과 rename 사이에서 프로세스 죽음.
- 결과: 그 청크 하나가 읽히지 않는다. 조용히 깨지는 것이 아니라 **복호화 단계에서
  오류가 난다**(압축 id 가 맞지 않으므로). 서버는 청크를 못 읽고 보고한다.
- **왜 못 고치는가:** 외부 파일 이름은 청크 좌표로 고정된다(`c.<x>.<z>.mcc`).
  Vanilla Anvil 과의 호환을 유지하는 한 두 버전을 동시에 둘 수 없다.
  세대를 파일 이름에 넣으면 Vanilla 가 그 청크를 못 읽고,
  저널을 두면 포맷이 바뀐다.
- **대안으로 검토했으나 채택하지 않은 것:** 외부 레코드 섹터의 남는 바이트에
  외부 파일 길이를 저장해 읽을 때 대조하는 방식.
  Vanilla 는 그 바이트를 무시하지만, **Vanilla 가 재사용한 섹터에는 과거 바이트가
  남아 있을 수 있어** Vanilla 이 쓴 외부 레코드에서 거짓 불일치가 난다.
  이 저장소에서 Vanilla 가 쓴 리전 파일을 만들어 검증할 수 없어 채택하지 않았다.

**이 창은 좁지만 0이 아니다.** 완전히 없애려면 저널 또는 세대 이름이 필요하고,
둘 다 Vanilla 호환 Anvil 포맷과 양립하지 않는다.

## 미검증

- 실제 전원 장애/프로세스 강제 종료(`kill -9`)로 재현하지 않았다.
  시험은 `write_record` 가 특정 지점에서 오류를 반환하는 것으로 장애를 흉내 냈다.
  실제 크래시에서는 `write_at` 이 페이지 캐시에만 있고 디스크에 안 내려간 상태가
  남을 수 있는데, 그 경우 헤더가 통째로 날아가 **오히려 옛 상태가 온전히 남는다.**
  이 차이는 시험으로 확인하지 않았다.
- 바닐라가 쓴 외부 청크 파일이 있는 리전을 이 저장소가 읽는 경로는 시험하지 않았다.

## 출처·라이선스

- 외부 코드 이식 없음. Vanilla `RegionFile` 의 외부 청크 규약(`c.<x>.<z>.mcc`,
  압축 id 의 bit 128)은 문서화된 공개 포맷이며 이미 구현되어 있었다.
