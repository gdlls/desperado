//! 속성 기반 시험 (§3, §9): 명세와 무관하게 생성한 입력으로 디코더·프레임·NBT·SNBT 의
//! 불변식을 확인한다.
//!
//! `fuzz/fuzz_targets/` 의 libFuzzer 표적 9개가 같은 불변식을 쓰지만, 그쪽은 야간 툴체인과
//! `cargo-fuzz` 가 있어야 돌고 이 저장소에는 둘 다 없다. 여기서는 같은 속성을 **결정적
//! 난수(SplitMix64)로 생성한 입력**으로 돌려서, 이 기계에서도 실제로 실행되는 검증으로
//! 만든다. 시드는 고정이라 실패는 재현된다.
//!
//! 공통 속성:
//!
//! - 어떤 바이트열을 넣어도 디코더는 패닉하지 않는다(비정상 패킷·악성 입력, SEC-02/05/06).
//! - 디코더가 한 번에 요구하는 메모리는 입력으로 설명할 수 있는 크기 안이다. 길이 필드를
//!   그대로 믿고 버퍼를 잡는 구현은 10 바이트 패킷으로 32 GiB 를 요구할 수 있다 — 전역
//!   할당자([`Bounded`])가 64 MiB 를 넘는 요구를 그 자리에서 중단시킨다.
//! - 인코더가 만든 프레임은 디코더에서 같은 바이트열로 돌아오고 남은 버퍼가 없다.
//! - 판독기가 받아들인 NBT 는 다시 인코딩할 수 있고, 그 인코딩은 고정점이다.
//! - SNBT 파서가 받아들인 값은 다시 포맷해도 파싱된다.

// 이 파일의 난수 생성기는 `u64` 를 임의의 폭으로 **일부러** 잘라서 임의 바이트·임의 정수를
// 만든다. 절단·부호 손실은 여기서는 버그가 아니라 생성 방식 그 자체다.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "난수 생성기가 u64 를 임의 폭으로 일부러 자른다"
)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;

use soulshale_nbt::{Budget, Compound, List, Tag, read, snbt, write};
use soulshale_protocol::State;
use soulshale_protocol::frame::{FrameDecoder, FrameEncoder, Limits};
use soulshale_protocol::sets::{
    ClientboundConfiguration, ClientboundLogin, ClientboundPlay, ClientboundStatus,
    ServerboundConfiguration, ServerboundHandshake, ServerboundLogin, ServerboundPlay,
    ServerboundStatus,
};

/// 결정적 난수(SplitMix64). 시드가 같으면 같은 수열이 나온다.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x005E_ED0F_1324)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// `0..n` (`n > 0`).
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }

    /// `lo..=hi`.
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = u64::try_from(hi - lo).unwrap_or(0).saturating_add(1);
        lo.saturating_add(i64::try_from(self.below(span)).unwrap_or(0))
    }

    /// `len` 바이트의 임의 바이트열.
    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }

    /// 길이가 `0..=max` 인 임의 바이트열.
    fn blob(&mut self, max: usize) -> Vec<u8> {
        let len = usize::try_from(self.below(u64::try_from(max).unwrap_or(0) + 1)).unwrap_or(0);
        self.bytes(len)
    }

    /// 짧은 문자열(길이 접두어 포함).
    fn string(&mut self, max: usize) -> Vec<u8> {
        let len = usize::try_from(self.below(u64::try_from(max).unwrap_or(0) + 1)).unwrap_or(0);
        let mut out = varint(i32::try_from(len).unwrap_or(0));
        out.extend(self.bytes(len));
        out
    }
}

/// 한 번의 할당으로 요청할 수 있는 최대 바이트.
///
/// 가장 큰 패킷 본문은 `compress::MAX_UNCOMPRESSED` = 8 MiB 다. 디코더가 그보다 훨씬 큰
/// 할당을 한 번에 요구한다면, 입력 길이에서 나올 수 없는 요구다 — 길이 필드를 믿고 버퍼를
/// 잡은 것이다. 여기서는 8 MiB 의 8배인 64 MiB 를 상한으로 삼는다: 정당한 구현이라면
/// 닿지 않고, 길이 필드를 믿은 구현은 즉시 걸린다.
const MAX_ALLOC: usize = 64 * 1024 * 1024;

thread_local! {
    /// 지금 디코딩 중인 입력. 상한을 넘는 할당이 나오면 이 값으로 위반을 지목한다.
    static CONTEXT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// 지금 디코딩 중인 입력을 기록한다. 위반이 없으면 아무 일도 일어나지 않는다.
fn context(parts: &[&str]) {
    let _ = CONTEXT.try_with(|c| {
        if let Ok(mut c) = c.try_borrow_mut() {
            c.clear();
            for part in parts {
                c.push_str(part);
            }
        }
    });
}

/// `VarInt` 인코딩(32비트 2의 보수, 7비트 묶음).
///
/// `u32` 로 바꿔 논리 시프트를 쓴다. `i32` 에 산술 시프트를 쓰면 음수가 0 이 되지 않아 루프가
/// 끝나지 않고, 시험 생성기가 32 GiB 를 채우다 죽는다(실제로 그랬다 — 전역 할당 가드가 이
/// 버그를 잡았다).
fn varint(v: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity(5);
    let mut u = v as u32;
    loop {
        let byte = (u & 0x7F) as u8;
        u >>= 7;
        if u == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}

/// 바이트열을 16진 문자열로.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// 할당 상한을 지키는 전역 할당자. 상한을 넘는 요구가 나오면 그 자리에서 중단하고,
/// 무엇을 디코딩하다가 그랬는지 찍는다.
///
/// 이 가드가 없으면 길이 필드를 믿은 디코더는 32 GiB 를 요구해 시험 프로세스 전체를
/// 죽이고, 그 과정에서 기계의 메모리를 실제로 채운다(관찰된 일: 작업 집합 8.5 GiB 에서
/// 계속 증가). 속성 시험은 "패닉이 없다"만으로는 부족하다 — **요청한 메모리가 입력에
/// 비례해야 한다**는 것까지 확인해야 한다.
#[derive(Debug)]
struct Bounded;

fn check(size: usize) {
    if size > MAX_ALLOC {
        use std::io::Write as _;
        let what = CONTEXT
            .try_with(|c| c.try_borrow().map(|c| c.clone()).unwrap_or_default())
            .unwrap_or_default();
        // `eprint!` 는 libtest 의 출력 캡처에 잡혀 프로세스가 죽을 때 사라진다. stderr 핸들에
        // 직접 써서 어떤 입력에서 나왔는지 항상 남긴다.
        let mut err = std::io::stderr();
        let _ = writeln!(
            err,
            "an allocation of {size} bytes was requested while decoding {what}"
        );
        let _ = err.flush();
        std::process::abort();
    }
}

// SAFETY: 모든 메서드가 `System` 에 같은 인자로 위임한다. `check` 는 할당 전에 크기만
// 검사하므로 할당자의 계약(정렬·크기·반환 포인터)을 바꾸지 않는다.
unsafe impl GlobalAlloc for Bounded {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        check(layout.size());
        // SAFETY: `layout` 를 그대로 전달한다.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` 와 `layout` 은 `alloc`/`realloc` 이 돌려준 값 그대로다.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        check(layout.size());
        // SAFETY: `layout` 를 그대로 전달한다.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        check(new_size);
        // SAFETY: `ptr`·`layout`·`new_size` 를 그대로 전달한다.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Bounded = Bounded;

/// 깊이 `depth` 의 임의 NBT 값. 나노 값은 인코딩 고정점 비교를 깨므로 넣지 않는다.
fn tag(rng: &mut Rng, depth: u32) -> Tag {
    let kinds = if depth >= 4 { 10 } else { 12 };
    match rng.below(kinds) {
        0 => Tag::Byte(rng.next() as i8),
        1 => Tag::Short(rng.next() as i16),
        2 => Tag::Int(rng.next() as i32),
        3 => Tag::Long(rng.next() as i64),
        4 => Tag::Float(f32::from_bits(rng.next() as u32) % 1.0e6),
        5 => Tag::Double(f64::from_bits(rng.next()) % 1.0e9),
        6 => {
            let n = usize::try_from(rng.below(9)).unwrap_or(0);
            Tag::ByteArray((0..n).map(|_| rng.next() as i8).collect())
        }
        7 => {
            let n = usize::try_from(rng.below(24)).unwrap_or(0);
            let text: String = (0..n)
                .map(|_| char::from_u32(0x20 + rng.below(0x5F) as u32).unwrap_or('a'))
                .collect();
            Tag::String(text)
        }
        8 => {
            let n = usize::try_from(rng.below(6)).unwrap_or(0);
            Tag::List(List((0..n).map(|_| tag(rng, depth + 1)).collect()))
        }
        9 => {
            let n = usize::try_from(rng.below(5)).unwrap_or(0);
            Tag::IntArray((0..n).map(|_| rng.next() as i32).collect())
        }
        10 => {
            let n = usize::try_from(rng.below(5)).unwrap_or(0);
            Tag::LongArray((0..n).map(|_| rng.next() as i64).collect())
        }
        _ => {
            let n = usize::try_from(rng.below(6)).unwrap_or(0);
            let mut compound = Compound::with_capacity(n);
            for i in 0..n {
                compound.insert(format!("k{i}"), tag(rng, depth + 1));
            }
            Tag::Compound(compound)
        }
    }
}

/// 모든 상태·방향의 패킷 집합. `$hex` 는 `$data` 의 16진 문자열(위반 지목용).
macro_rules! each_set {
    // `$name` 은 `tt` 다: 이름을 쓰지 않는 호출(`|_, set| …`)도 같은 규칙으로 받는다.
    ($data:expr, $hex:expr, |$name:tt, $set:ident| $body:block) => {{
        let $set = ServerboundHandshake::decode($data);
        let label = "ServerboundHandshake";
        context(&[label, " body=", $hex]);
        #[allow(clippy::redundant_locals, reason = "매크로가 이름을 통일한다")]
        let $name = label;
        $body
        let $set = ServerboundStatus::decode($data);
        let label = "ServerboundStatus";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ServerboundLogin::decode($data);
        let label = "ServerboundLogin";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ServerboundConfiguration::decode($data);
        let label = "ServerboundConfiguration";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ServerboundPlay::decode($data);
        let label = "ServerboundPlay";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ClientboundStatus::decode($data);
        let label = "ClientboundStatus";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ClientboundLogin::decode($data);
        let label = "ClientboundLogin";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ClientboundConfiguration::decode($data);
        let label = "ClientboundConfiguration";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
        let $set = ClientboundPlay::decode($data);
        let label = "ClientboundPlay";
        context(&[label, " body=", $hex]);
        let $name = label;
        $body
    }};
}

/// 임의 바이트열을 어느 패킷 집합에 넣어도 패닉하지 않는다(SEC-02, SEC-05).
#[test]
fn random_bytes_never_panic_in_any_packet_set() {
    let mut rng = Rng::new(0x5EED_0001);
    for i in 0..40_000u64 {
        let data = rng.blob(192);
        let hexed = hex(&data);
        each_set!(&data, &hexed, |name, set| {
            // 여기까지 오면 패닉이 없었다는 뜻이다. 받아들인 패킷의 부수 API 도 확인한다.
            if let Ok(packet) = set {
                let _ = (packet.cost(), packet.name());
            }
            let _ = name;
        });
        // 길이 접두어를 큰 값으로 위조한 입력: 할당 상한을 넘는 요청이 와도 패닉이 없어야 한다.
        if i % 8 == 0 {
            let mut forged = varint(i32::MAX);
            forged.extend(rng.bytes(16));
            let forged_hex = hex(&forged);
            each_set!(&forged, &forged_hex, |_, set| {
                let _ = set;
            });
        }
    }
}

/// 알려진 패킷 id 뒤에 임의 본문이 붙은 입력도 패닉하지 않는다(SEC-02, SEC-06).
/// 순수 임의 바이트열은 깊은 디코더(아이템 스택, 텍스트, NBT 컴포넌트)까지 거의 닿지 않으므로
/// id 를 맞춰서 본문 디코더로 들어간다.
#[test]
fn a_known_packet_id_with_a_random_body_never_panics() {
    let mut rng = Rng::new(0x5EED_0002);
    let serverbound = soulshale_protocol::ids::play::serverbound::NAMES.len();
    let clientbound = soulshale_protocol::ids::play::clientbound::NAMES.len();
    for _ in 0..40_000u64 {
        let id = i32::try_from(rng.below(serverbound as u64)).unwrap_or(0);
        let mut body = varint(id);
        match rng.below(4) {
            0 => body.extend(rng.blob(96)),
            1 => body.extend(rng.string(64)),
            2 => {
                for _ in 0..rng.below(6) {
                    let v = rng.range(-4, 64) as i32;
                    body.extend(varint(v));
                }
                body.extend(rng.blob(32));
            }
            _ => {
                let v = rng.range(0, 8) as i32;
                body.extend(varint(v));
                body.extend(rng.blob(48));
            }
        }
        context(&["ServerboundPlay id=", &id.to_string(), " body=", &hex(&body)]);
        if let Ok(packet) = ServerboundPlay::decode(&body) {
            let _ = (packet.cost(), packet.name());
        }
        let id = i32::try_from(rng.below(clientbound as u64)).unwrap_or(0);
        let mut body = varint(id);
        body.extend(rng.blob(96));
        context(&["ClientboundPlay id=", &id.to_string(), " body=", &hex(&body)]);
        if let Ok(packet) = ClientboundPlay::decode(&body) {
            let _ = (packet.cost(), packet.name());
        }
    }
}

/// 인코더가 만든 프레임은 디코더에서 같은 바이트열로 돌아오고, 남은 버퍼가 없다.
/// 압축 임계값과 암호화를 임의로 켠다.
#[test]
fn a_framed_body_comes_back_unchanged() {
    let mut rng = Rng::new(0x5EED_0003);
    let thresholds = [-1i32, 0, 1, 16, 64, 256, 1024];
    for i in 0..6_000u64 {
        let len = 1 + usize::try_from(rng.below(4096)).unwrap_or(0);
        let body = rng.bytes(len);
        context(&["FrameEncoder body of ", &len.to_string(), " bytes"]);
        let threshold = thresholds[rng.below(thresholds.len() as u64) as usize];
        let secret = [rng.next() as u8; 16];
        let mut encoder = FrameEncoder::new();
        let mut decoder = FrameDecoder::new();
        decoder.set_limits(Limits::PLAY);
        if threshold >= 0 {
            encoder.set_compression(threshold);
            decoder.set_compression(threshold);
        }
        if i % 2 == 1 {
            encoder.enable_encryption(&secret);
            decoder.enable_encryption(&secret);
        }
        let mut wire = Vec::new();
        if encoder.body(&body, &mut wire).is_err() {
            continue;
        }
        decoder.push(&wire);
        let frame = decoder
            .next_frame()
            .expect("own frame must decode")
            .expect("own frame must be complete");
        assert_eq!(frame, &body[..], "frame round-trip lost bytes");
        assert_eq!(decoder.buffered(), 0, "bytes left after a whole frame");
    }
}

/// 여러 프레임을 한 번에 넣어도 순서대로 모두 돌아온다.
#[test]
fn frames_come_back_in_order() {
    let mut rng = Rng::new(0x5EED_0004);
    for _ in 0..600u64 {
        let count = 1 + usize::try_from(rng.below(12)).unwrap_or(0);
        let bodies: Vec<Vec<u8>> = (0..count)
            .map(|_| {
                let len = 1 + usize::try_from(rng.below(512)).unwrap_or(0);
                rng.bytes(len)
            })
            .collect();
        let threshold = if rng.below(2) == 0 { -1 } else { 64 };
        context(&["FrameEncoder ", &count.to_string(), " frames"]);
        let mut encoder = FrameEncoder::new();
        let mut decoder = FrameDecoder::new();
        decoder.set_limits(Limits::PLAY);
        if threshold >= 0 {
            encoder.set_compression(threshold);
            decoder.set_compression(threshold);
        }
        let mut wire = Vec::new();
        for body in &bodies {
            encoder.body(body, &mut wire).expect("encode");
        }
        // 한 번에 넣지 않고 임의 크기로 잘라 넣는다: 프레임 경계가 스트림 중간에 있어도 된다.
        let mut at = 0usize;
        let mut got: Vec<Vec<u8>> = Vec::new();
        while at < wire.len() {
            let step = 1 + usize::try_from(rng.below(64)).unwrap_or(0);
            let end = at.saturating_add(step).min(wire.len());
            decoder.push(&wire[at..end]);
            at = end;
            while let Some(frame) = decoder.next_frame().expect("decode") {
                got.push(frame.to_vec());
            }
        }
        assert_eq!(got, bodies, "frames came back in another order or count");
        assert_eq!(decoder.buffered(), 0);
    }
}

/// 임의 바이트열을 프레임 디코더에 넣어도 패닉하지 않고, 나온 프레임은 그 상태의 상한을 넘지
/// 않는다(SEC-02, SEC-03, SEC-05). `fuzz/fuzz_targets/frame_decode.rs` 의 불변식 그대로에
/// 상태 5개, 임의 크기로 잘라 넣기, 암호화를 더했다. 프로토콜 오류(`Err`)는 정상적인 결과다 —
/// 서버는 연결을 닫으면 된다. 요구하는 것은 패닉이 없을 것과 상한 준수의 둘뿐이다.
#[test]
fn random_bytes_never_panic_in_the_frame_decoder() {
    const STATES: [State; 5] = [
        State::Handshake,
        State::Status,
        State::Login,
        State::Configuration,
        State::Play,
    ];
    let mut rng = Rng::new(0x5EED_0005);
    for i in 0..40_000u64 {
        let limits = STATES[rng.below(STATES.len() as u64) as usize].limits();
        let mut decoder = FrameDecoder::new();
        decoder.set_limits(limits);
        if rng.below(3) == 0 {
            decoder.set_compression(i32::try_from(rng.below(512)).unwrap_or(0));
        }
        if i % 5 == 0 {
            decoder.enable_encryption(&[i as u8; 16]);
        }
        let data = rng.blob(256);
        let hexed = hex(&data);
        context(&["FrameDecoder body=", &hexed]);
        let step = 1 + usize::try_from(rng.below(32)).unwrap_or(0);
        'pieces: for piece in data.chunks(step) {
            decoder.push(piece);
            loop {
                match decoder.next_frame() {
                    Ok(Some(frame)) => assert!(
                        frame.len() <= limits.max_uncompressed,
                        "a frame of {} bytes is over the {} byte limit",
                        frame.len(),
                        limits.max_uncompressed
                    ),
                    Ok(None) => break,
                    Err(_) => break 'pieces,
                }
            }
        }
    }
}

/// 판독기가 받아들인 NBT 는 다시 인코딩할 수 있고, 그 인코딩은 고정점이다(SEC-03, SEC-04).
#[test]
fn accepted_nbt_is_a_fixed_point_of_its_encoding() {
    let mut rng = Rng::new(0x5EED_0006);
    let mut accepted = 0u64;
    for _ in 0..3_000u64 {
        let value = tag(&mut rng, 0);
        let mut first = Vec::new();
        if write::write_network(&value, &mut first).is_err() {
            continue;
        }
        context(&["NBT fixed point body=", &hex(&first)]);
        let again = read::read_network(&mut &first[..], &mut Budget::file())
            .expect("re-encoded NBT must be readable")
            .expect("re-encoded NBT is not empty");
        let mut second = Vec::new();
        write::write_network(&again, &mut second).expect("re-read NBT must be encodable");
        assert_eq!(first, second, "NBT encoding is not a fixed point");
        accepted += 1;
    }
    assert!(accepted > 100, "the generator produced only {accepted} tags");
}

/// 임의 바이트열을 NBT 판독기에 넣어도 패닉하지 않는다(SEC-03, SEC-04).
#[test]
fn random_bytes_never_panic_in_the_nbt_reader() {
    let mut rng = Rng::new(0x5EED_0007);
    for i in 0..40_000u64 {
        let data = rng.blob(256);
        let hexed = hex(&data);
        context(&["NBT body=", &hexed]);
        let mut input = &data[..];
        let _ = read::read_network(&mut input, &mut Budget::network());
        let _ = read::skip_network(&data, &mut Budget::network());
        let _ = read::read_named(&mut &data[..], &mut Budget::network());
        // 깊은 중첩을 위조한 입력: 깊이 상한이 없으면 스택이 넘는다.
        if i % 16 == 0 {
            let mut nested = Vec::new();
            for _ in 0..2048 {
                nested.push(10u8); // compound
                nested.extend([0, 0]); // empty name
            }
            nested.push(0);
            let _ = read::read_network(&mut &nested[..], &mut Budget::network());
        }
    }
}

/// SNBT 파서는 패닉하지 않고, 받아들인 값은 다시 포맷해도 파싱된다(SEC-04).
#[test]
fn formatted_snbt_parses_again() {
    // SNBT 문법 기호를 포함한 작은 알파벳: 임의 문자열보다 받아들여지는 비율이 높다.
    const ALPHABET: &[u8] = b"{}[]:,;\"'0123456789.bBslLdf+-_ eE";
    let mut rng = Rng::new(0x5EED_0008);
    let mut accepted = 0u64;
    for _ in 0..60_000u64 {
        let len = usize::try_from(rng.below(48)).unwrap_or(0);
        let text: String = (0..len)
            .map(|_| char::from(ALPHABET[rng.below(ALPHABET.len() as u64) as usize]))
            .collect();
        context(&["SNBT ", &text]);
        let _ = snbt::parse_compound(&text);
        if let Ok(value) = snbt::parse(&text) {
            let formatted = snbt::to_string(&value);
            snbt::parse(&formatted)
                .unwrap_or_else(|e| panic!("formatted SNBT must parse again: {formatted} ({e})"));
            accepted += 1;
        }
    }
    assert!(
        accepted > 100,
        "the generator produced only {accepted} accepted SNBT values"
    );
}
