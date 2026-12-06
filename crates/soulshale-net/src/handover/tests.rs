#![cfg(target_os = "linux")]

use super::*;
use soulshale_protocol::cipher::Cfb8;
use soulshale_protocol::frame::FrameDecoder;
use soulshale_protocol::sets::ClientboundPlay;
use soulshale_protocol::types::Uuid;
use std::io::Read;
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::fd::{AsRawFd, IntoRawFd};

/// A connected pair: (the server's side, the client's side).
fn pair() -> (TcpListener, TcpStream, TcpStream) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let client = TcpStream::connect(listener.local_addr().expect("addr")).expect("connect");
    let (server, _) = listener.accept().expect("accept");
    (listener, server, client)
}

fn handed(stream: TcpStream, write_cipher: Option<[u8; 32]>, threshold: i32) -> Handed {
    Handed {
        stream,
        profile: GameProfile {
            id: Uuid(0x1234_5678_9abc_def0),
            name: "Alex".to_owned(),
            properties: Vec::new(),
        },
        address: "203.0.113.7:51234".parse().expect("address"),
        protocol: soulshale_protocol::PROTOCOL_VERSION,
        info: ClientInfo::default(),
        brand: Some("vanilla".to_owned()),
        standing: Some(Standing::from_bits(1)),
        threshold,
        read_cipher: Some([7; 32]),
        write_cipher,
        pending: vec![1, 2, 3],
        virtual_host: Some("play.example.org:25565".to_owned()),
    }
}

/// The first packet the client reads from `stream` through its cipher and threshold.
fn read_packet(client: &mut TcpStream, cipher: Option<&[u8; 32]>, threshold: i32) -> Vec<u8> {
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    let mut bytes = Vec::new();
    client.read_to_end(&mut bytes).expect("read");
    // The client decrypts with the same CFB8 state the server encrypted with.
    let mut decoder = FrameDecoder::resume(None, threshold, &[]);
    if let Some(state) = cipher {
        let mut c = Cfb8::resume(state);
        c.decrypt(&mut bytes);
    }
    decoder.push(&bytes);
    decoder
        .next_frame()
        .expect("frame")
        .expect("a whole frame")
        .to_vec()
}

#[test]
fn package_survives_encoding() {
    let (listener, server, _client) = pair();
    let udp = UdpSocket::bind("127.0.0.1:0").expect("udp");
    let mut package = Package {
        listener: Some(listener),
        connections: vec![handed(server, Some([9; 32]), 256)],
        bedrock: Some(BedrockSockets {
            udp,
            signaling: None,
        }),
        started: 1_700_000_000_123,
    };
    let data = package.encode();
    // The decoded package owns the descriptors now.
    let listener_fd = package.listener.take().map(IntoRawFd::into_raw_fd);
    let streams: Vec<i32> = std::mem::take(&mut package.connections)
        .into_iter()
        .map(|c| c.stream.into_raw_fd())
        .collect();
    let udp_fd = package.bedrock.take().map(|b| b.udp.into_raw_fd());
    drop(package);

    let mut decoded = Package::decode(&data, -1).expect("decode");
    assert_eq!(decoded.started, 1_700_000_000_123);
    assert_eq!(
        decoded.listener.as_ref().map(AsRawFd::as_raw_fd),
        listener_fd
    );
    let bedrock = decoded.take_bedrock().expect("bedrock sockets");
    assert_eq!(Some(bedrock.udp.as_raw_fd()), udp_fd);
    assert!(bedrock.signaling.is_none());
    let connections = std::mem::take(&mut decoded.connections);
    let [c] = <[Handed; 1]>::try_from(connections).expect("one connection");
    assert_eq!(vec![c.stream.as_raw_fd()], streams);
    assert_eq!(c.profile.name, "Alex");
    assert_eq!(c.profile.id, Uuid(0x1234_5678_9abc_def0));
    assert_eq!(c.address.to_string(), "203.0.113.7:51234");
    assert_eq!(c.info, ClientInfo::default());
    assert_eq!(c.brand.as_deref(), Some("vanilla"));
    assert_eq!(c.standing, Some(Standing::from_bits(1)));
    assert_eq!(c.threshold, 256);
    assert_eq!(c.read_cipher, Some([7; 32]));
    assert_eq!(c.write_cipher, Some([9; 32]));
    assert_eq!(c.pending, vec![1, 2, 3]);
    assert_eq!(c.virtual_host.as_deref(), Some("play.example.org:25565"));
}

#[test]
fn package_of_format_1_is_read() {
    // 0.1.0-beta.14: magic, listener, no connections.
    let mut data = b"SSHO\x01".to_vec();
    data.extend_from_slice(&(-1i32).to_be_bytes());
    data.push(0);
    let package = Package::decode(&data, -1).expect("format 1");
    assert!(package.listener.is_none() && package.bedrock.is_none());
    assert_eq!(package.players(), 0);
}

#[test]
fn package_of_another_format_is_refused() {
    let mut data = MAGIC.to_vec();
    if let Some(version) = data.last_mut() {
        *version = FORMAT.wrapping_add(7);
    }
    data.extend_from_slice(&(-1i32).to_be_bytes());
    assert!(Package::decode(&data, -1).is_err());
}

#[test]
fn truncated_package_takes_no_foreign_descriptor() {
    // A descriptor number of standard error or the memory file itself is never taken.
    let mut data = MAGIC.to_vec();
    data.extend_from_slice(&2i32.to_be_bytes());
    let package = Package::decode(&data, -1);
    assert!(package.is_err());
    // Standard error is still open.
    // SAFETY: fcntl only reads the flags of descriptor 2.
    assert!(unsafe { libc::fcntl(2, libc::F_GETFD) } >= 0);
}

#[test]
fn farewell_is_encrypted_and_compressed_like_the_stream() {
    let (_listener, server, mut client) = pair();
    let state = Cfb8::new(&[5; 16]).state();
    let mut package = Package::default();
    package.connections.push(handed(server, Some(state), 0));
    let reason = Component::text("Updating");
    package.kick(&reason);
    let frame = read_packet(&mut client, Some(&state), 0);
    match ClientboundPlay::decode(&frame).expect("packet") {
        ClientboundPlay::Disconnect(d) => assert_eq!(d.reason, reason),
        other => panic!("not a disconnect: {other:?}"),
    }
}

#[test]
fn dropped_package_tells_the_players() {
    let (_listener, server, mut client) = pair();
    let mut package = Package::default();
    package.connections.push(handed(server, None, -1));
    drop(package);
    let frame = read_packet(&mut client, None, -1);
    match ClientboundPlay::decode(&frame).expect("packet") {
        ClientboundPlay::Disconnect(d) => assert_eq!(d.reason, failed_message()),
        other => panic!("not a disconnect: {other:?}"),
    }
}

#[test]
fn other_protocol_gets_no_farewell() {
    let (_listener, server, _client) = pair();
    let mut c = handed(server, None, -1);
    c.protocol = soulshale_protocol::PROTOCOL_VERSION.wrapping_sub(1);
    assert!(c.farewell(&Component::text("x")).is_none());
}

#[test]
fn new_program_sits_next_to_the_program() {
    assert_eq!(
        new_program(Path::new("/srv/mc/soulshale")),
        PathBuf::from("/srv/mc/soulshale.new")
    );
    assert!(check(Path::new("/nonexistent/soulshale.new")).is_err());
}
