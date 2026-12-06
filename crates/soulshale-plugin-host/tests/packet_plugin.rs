//! Builds the 1.x packet test plugin (`crates/soulshale-plugin-host/tests/v1/packet`) as a real `cdylib` and drives
//! its packet listeners through the C ABI and the packet tap, the way the network layer does:
//! the bit mask follows the listeners (also added and removed at run time), a listener per
//! receiver copies the packet for that receiver only, a listener per broadcast runs once and
//! keeps one shared buffer, a serverbound packet is cancelled, and packets the plugin sends
//! or feeds in as if a client sent them reach the server.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use soulshale_plugin_host::{PluginHost, Sender, ServerHost, Settings, loader};
use soulshale_protocol::frame::encode_body;
use soulshale_protocol::packets::play::clientbound::{
    KeepAlive, SetPlayerTeam, SystemChat, TeamAction, TeamParameters,
};
use soulshale_protocol::packets::play::serverbound::Punch;
use soulshale_protocol::tap::{Peer, Verdict};
use soulshale_protocol::text::Component;
use soulshale_protocol::{Direction, Packet, Reader, SharedPacket, State};

const ALEX: u128 = 0x069a_79f4_44e9_4726_a5be_fca9_0e38_aaf5;
const STEVE: u128 = 0x8667_ba71_b85a_4004_af54_457a_9734_eed7;

#[derive(Default)]
struct FakeServer {
    messages: Mutex<Vec<String>>,
    /// Packets plugins sent: receiver, body, past the listeners.
    packets: Mutex<Vec<(u128, Vec<u8>, bool)>>,
    /// Packets plugins fed in: sender, body, past the listeners.
    received: Mutex<Vec<(u128, Vec<u8>, bool)>>,
}

impl ServerHost for FakeServer {
    fn player_world(&self, _: u128) -> Option<u32> {
        Some(0)
    }

    fn is_operator(&self, _: u128) -> bool {
        false
    }

    fn spawn_background(&self, job: Box<dyn FnOnce() + Send>) {
        job();
    }

    fn shutdown(&self, reason: &str) {
        panic!("unexpected shutdown: {reason}");
    }

    fn run_on_world(&self, _: u32, _: soulshale_plugin_host::WorldTask) -> bool {
        false
    }

    fn plugin_disabled(&self, _: &str) {}
}

struct FakeWorld;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Builds the example in its own target directory (the outer cargo holds the workspace's).
fn build_example() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| root().join("target"), PathBuf::from)
        .join("plugin-tests");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(root())
        .args(["build", "-q", "-p", "soulshale-v1-packets", "--target-dir"])
        .arg(&target)
        .status()
        .expect("run cargo");
    assert!(status.success(), "building the example plugin failed");
    target
        .join("debug")
        .join(loader::library_file("soulshale_v1_packets"))
}

fn decode<P: Packet>(body: &[u8]) -> P {
    let mut reader = Reader::new(body);
    assert_eq!(reader.varint().unwrap(), P::ID, "packet id");
    P::decode(&mut reader).expect("the packet decodes")
}

fn peer(player: u128) -> Peer {
    Peer {
        connection: 7,
        player,
        address: None,
    }
}

fn team(visibility: i32) -> SetPlayerTeam {
    SetPlayerTeam {
        name: "red".to_owned(),
        action: TeamAction::Add(
            Box::new(TeamParameters {
                display_name: Component::text("Red"),
                prefix: Component::empty(),
                suffix: Component::empty(),
                nametag_visibility: visibility,
                collision_rule: 0,
                color: Some(12),
                options: 0,
            }),
            vec!["Steve".to_owned()],
        ),
    }
}

#[test]
fn packet_plugin_listens_rewrites_and_cancels() {
    let library = build_example();
    let dir = std::env::temp_dir().join(format!("soulshale-packet-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("plugins/packets");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::copy(
        root().join("crates/soulshale-plugin-host/tests/v1/packet/plugin.toml"),
        package.join("plugin.toml"),
    )
    .unwrap();
    std::fs::copy(&library, package.join(library.file_name().unwrap())).unwrap();
    let config = std::fs::read_to_string(
        root().join("crates/soulshale-plugin-host/tests/v1/packet/config.toml"),
    )
    .unwrap()
    .replace("prefix = \"\"", "prefix = \"[Server] \"")
    .replace("read-only = false", "read-only = true");
    std::fs::write(package.join("config.toml"), config).unwrap();

    let host = PluginHost::load(
        &dir.join("plugins"),
        Settings {
            enabled: true,
            skip_crashed: false,
            development: true,
            pins: String::new(),
            skip: Vec::new(),
            data_version: 1,
            server_jar: None,
        },
    );
    assert_eq!(host.plugins(), ["packets"]);
    let server = Arc::new(FakeServer::default());
    host.set_server(Arc::clone(&server) as Arc<dyn ServerHost>);
    let mut dispatcher = soulshale_command::Dispatcher::<u32>::new();
    host.register_commands(&mut dispatcher, |n| n);
    let command = |name: &str| {
        let root = dispatcher.find(&["nametags"]).expect("/nametags exists");
        let node = dispatcher.child(root, name).unwrap();
        dispatcher.node(node).unwrap().command.unwrap()
    };
    let punch = dispatcher
        .find(&["punch"])
        .and_then(|node| dispatcher.node(node).unwrap().command)
        .expect("/punch exists");
    host.enable_all(&mut soulshale_plugin_host::NoWorlds);
    let tap = Arc::clone(host.packet_tap());
    let sign_update = soulshale_data::packets::play::serverbound::SIGN_UPDATE;
    let chat = soulshale_data::packets::play::serverbound::CHAT;

    // The mask holds exactly the packet types with a listener.
    assert!(tap.active(Direction::Clientbound) && tap.active(Direction::Serverbound));
    assert!(tap.wants(Direction::Clientbound, State::Play, SystemChat::ID));
    assert!(tap.wants(Direction::Serverbound, State::Play, sign_update));
    assert!(!tap.wants(Direction::Serverbound, State::Play, chat));
    assert!(!tap.wants(Direction::Clientbound, State::Play, KeepAlive::ID));
    assert!(!tap.wants(Direction::Clientbound, State::Configuration, SystemChat::ID));
    // Nobody hides name tags yet: team packets have no listener and cost nothing.
    assert!(!tap.wants(Direction::Clientbound, State::Play, SetPlayerTeam::ID));
    let red = SharedPacket::of(&team(0));
    assert!(matches!(tap.shared(State::Play, &red), Verdict::Pass));
    assert_eq!(
        tap.clientbound(peer(ALEX), State::Play, red.body(), false),
        Verdict::Pass
    );

    // `/nametags off`: the listener is added at run time, and Alex alone gets a team with
    // everyone else in it.
    let alex = Sender {
        kind: soulshale_abi::sender::PLAYER,
        player: Some(ALEX),
        world: Some(0),
        pos: [0.0; 3],
    };
    assert_eq!(
        host.execute_command(command("off"), &alex, "nametags off", &[], None),
        Some(1)
    );
    assert!(tap.wants(Direction::Clientbound, State::Play, SetPlayerTeam::ID));
    {
        let packets = server.packets.lock().unwrap();
        let [(to, body, skip)] = packets.as_slice() else {
            panic!("one packet for Alex, got {}", packets.len());
        };
        assert_eq!((*to, *skip), (ALEX, false));
        let sent: SetPlayerTeam = decode(body);
        let TeamAction::Add(parameters, members) = sent.action else {
            panic!("a new team");
        };
        assert_eq!(parameters.nametag_visibility, 1);
        assert_eq!(members, ["Steve"]);
    }

    // Per receiver: Alex gets a copy without name tags, Steve the shared buffer. A new
    // shared packet, as every broadcast is.
    let red = SharedPacket::of(&team(0));
    assert!(matches!(tap.shared(State::Play, &red), Verdict::Pass));
    let Verdict::Replace(for_alex) = tap.clientbound(peer(ALEX), State::Play, red.body(), false)
    else {
        panic!("Alex's team packet is rewritten");
    };
    let mut expected = team(1);
    assert_eq!(decode::<SetPlayerTeam>(&for_alex), expected);
    assert_eq!(
        tap.clientbound(peer(STEVE), State::Play, red.body(), false),
        Verdict::Pass
    );
    // A team that hides its name tags already, and packets without parameters, stay shared.
    expected.name = "blue".to_owned();
    for untouched in [
        expected,
        SetPlayerTeam {
            name: "red".to_owned(),
            action: TeamAction::Join(vec!["Alex".to_owned()]),
        },
    ] {
        assert_eq!(
            tap.clientbound(peer(ALEX), State::Play, &encode_body(&untouched), true),
            Verdict::Pass
        );
    }

    // Per broadcast: the prefix is put in front once, and all receivers share the result.
    let hello = SharedPacket::of(&SystemChat {
        content: Component::text("Hello"),
        overlay: false,
    });
    let (Verdict::Replace(first), Verdict::Replace(second)) = (
        tap.shared(State::Play, &hello),
        tap.shared(State::Play, &hello),
    ) else {
        panic!("the system message is rewritten");
    };
    assert!(Arc::ptr_eq(&first, &second), "one buffer for all receivers");
    assert_eq!(
        decode::<SystemChat>(first.body()).content.plain(),
        "[Server] Hello"
    );
    assert_eq!(
        tap.clientbound(peer(STEVE), State::Play, first.body(), false),
        Verdict::Pass
    );
    // A message for one player passes the same listener on its way out.
    let Verdict::Replace(single) = tap.clientbound(peer(STEVE), State::Play, hello.body(), true)
    else {
        panic!("the system message is rewritten");
    };
    assert_eq!(single, first.body());
    // Texts above the hotbar are left alone.
    let overlay = SharedPacket::of(&SystemChat {
        content: Component::text("Hello"),
        overlay: true,
    });
    assert!(matches!(tap.shared(State::Play, &overlay), Verdict::Pass));

    // Serverbound: the sign edit is cancelled before the game sees it.
    assert_eq!(
        tap.serverbound(
            peer(ALEX),
            State::Play,
            &[u8::try_from(sign_update).unwrap(), 0]
        ),
        Verdict::Drop
    );
    assert_eq!(
        tap.serverbound(peer(ALEX), State::Play, &[u8::try_from(chat).unwrap(), 0]),
        Verdict::Pass
    );
    assert_eq!(
        host.execute_command(command("status"), &alex, "nametags status", &[], None),
        Some(1)
    );
    assert!(
        server
            .messages
            .lock()
            .unwrap()
            .iter()
            .any(|m| m.contains("1 viewers without name tags, 1 sign edits blocked")),
        "{:?}",
        server.messages.lock().unwrap()
    );

    // A player who joins is added to Alex's hidden team.
    server.packets.lock().unwrap().clear();
    host.player_join(&mut FakeWorld, STEVE, "Steve", "\"Steve joined the game\"");
    {
        let packets = server.packets.lock().unwrap();
        let [(to, body, _)] = packets.as_slice() else {
            panic!("one packet for Alex, got {}", packets.len());
        };
        assert_eq!(*to, ALEX);
        assert_eq!(
            decode::<SetPlayerTeam>(body).action,
            TeamAction::Join(vec!["Steve".to_owned()])
        );
    }

    // `/nametags on`: the team is removed and so is the listener.
    assert_eq!(
        host.execute_command(command("on"), &alex, "nametags on", &[], None),
        Some(1)
    );
    assert_eq!(
        decode::<SetPlayerTeam>(&server.packets.lock().unwrap().last().unwrap().1).action,
        TeamAction::Remove
    );
    assert!(!tap.wants(Direction::Clientbound, State::Play, SetPlayerTeam::ID));
    let red = SharedPacket::of(&team(0));
    assert_eq!(
        tap.clientbound(peer(ALEX), State::Play, red.body(), false),
        Verdict::Pass
    );

    // `/punch`: an arm swing fed in as if Alex's client sent it, through the listeners.
    assert_eq!(
        host.execute_command(punch, &alex, "punch", &[], None),
        Some(1)
    );
    assert_eq!(
        server.received.lock().unwrap().as_slice(),
        [(ALEX, encode_body(&Punch), false)]
    );

    host.disable_all();
    let _ = std::fs::remove_dir_all(&dir);
}

mod v2_fakes {
    //! The ABI 2 side of the fakes.

    use soulshale_abi::v2::players::PlayerInfo;
    use soulshale_abi::v2::{Uuid, WorldHandle};
    use soulshale_plugin_host::Text;
    use soulshale_plugin_host::v2::{self, Owned, Subject};

    use super::{FakeServer, FakeWorld};

    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_bedrock,
        soulshale_abi::v2::bedrock,
        global,
        v2::BedrockGlobal,
        FakeServer
    );
    impl v2::WorldHandles for FakeServer {
        fn current_handle(&self, index: u32) -> Option<soulshale_abi::v2::WorldHandle> {
            Some(soulshale_abi::v2::WorldHandle {
                index,
                generation: 0,
            })
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_blocks,
        soulshale_abi::v2::blocks,
        global,
        v2::BlocksGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_bossbars,
        soulshale_abi::v2::bossbars,
        global,
        v2::BossBarsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_chunks,
        soulshale_abi::v2::chunks,
        global,
        v2::ChunksGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_commands,
        soulshale_abi::v2::commands,
        global,
        v2::CommandsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_data,
        soulshale_abi::v2::data,
        global,
        v2::DataGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_hosting,
        soulshale_abi::v2::hosting,
        global,
        v2::HostingGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_maps,
        soulshale_abi::v2::maps,
        global,
        v2::MapsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_items,
        soulshale_abi::v2::items,
        global,
        v2::ItemsGlobal,
        FakeServer
    );
    impl v2::PlayersGlobal for FakeServer {
        fn online(&self, _: &v2::Caller<'_>, out: &mut dyn FnMut(&Uuid)) -> v2::Result<()> {
            for p in [super::ALEX, super::STEVE] {
                out(&Uuid::from_u128(p));
            }
            Ok(())
        }
        fn name(&self, _: &v2::Caller<'_>, player: Uuid) -> v2::Result<String> {
            match player.to_u128() {
                super::ALEX => Ok("Alex".to_owned()),
                super::STEVE => Ok("Steve".to_owned()),
                _ => Err(v2::Error::not_found("offline")),
            }
        }
        fn info(&self, _: &v2::Caller<'_>, _: Uuid) -> v2::Result<PlayerInfo> {
            Ok(PlayerInfo {
                size: soulshale_abi::size_of::<PlayerInfo>(),
                world: WorldHandle {
                    index: 0,
                    generation: 0,
                },
                game_mode: 0,
                op_level: 0,
                ping: 0,
            })
        }
        fn send_message(&self, _: &v2::Caller<'_>, _: Uuid, text: Text<'_>) -> v2::Result<()> {
            let (Text::Plain(s) | Text::Json(s)) = text;
            self.messages
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(s.to_owned());
            Ok(())
        }
        fn kick(&self, _: &v2::Caller<'_>, _: Uuid, _: Text<'_>) -> v2::Result<()> {
            Ok(())
        }
        fn set_tab_list(
            &self,
            _: &v2::Caller<'_>,
            _: Uuid,
            _: Text<'_>,
            _: Text<'_>,
        ) -> v2::Result<()> {
            Ok(())
        }

        fn find(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::Uuid> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn client(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::players::ClientInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_action_bar(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_plugin_host::Text<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_title(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::TitleSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn play_sound(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::SoundSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn stop_sound(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &str,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn spawn_particle(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::ParticleSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn transfer(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &str,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn move_to(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::Location,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn saved_data(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<Vec<u8>> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn save_data(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[u8],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_block_changes(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[soulshale_abi::v2::players::BlockChange],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_sign(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_abi::v2::BlockPos,
            _: &soulshale_abi::v2::players::SignSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_equipment(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: i32,
            _: &[soulshale_abi::v2::players::EquipmentItem],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn push_resource_pack(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::ResourcePackSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn pop_resource_pack(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_abi::Uuid,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_list_name(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_plugin_host::Text<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_list_order(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn play_times(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::players::PlayTimes> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn position(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::players::PlayerPosition> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn positions(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn FnMut(&soulshale_abi::v2::players::PlayerPosition),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    impl v2::NetworkGlobal for FakeServer {
        fn reconfigure(&self, _: &v2::Caller<'_>, _: soulshale_abi::Uuid) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn send_connection(&self, _: &v2::Caller<'_>, _: u64, _: &[u8], _: u32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn receive_connection(
            &self,
            _: &v2::Caller<'_>,
            _: u64,
            _: &[u8],
            _: u32,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn hold_configuration(&self, _: &v2::Caller<'_>, _: u64) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_login_profile(
            &self,
            _: &v2::Caller<'_>,
            _: u64,
            _: soulshale_abi::Uuid,
            _: &str,
            _: &str,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn release_configuration(&self, _: &v2::Caller<'_>, _: u64) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn send(
            &self,
            _: &v2::Caller<'_>,
            player: Uuid,
            body: &[u8],
            flags: u32,
        ) -> v2::Result<()> {
            let skip = flags & soulshale_abi::v2::network::packet_send::SKIP_LISTENERS != 0;
            self.packets
                .lock()
                .unwrap()
                .push((player.to_u128(), body.to_vec(), skip));
            Ok(())
        }

        fn receive(
            &self,
            _: &v2::Caller<'_>,
            player: Uuid,
            body: &[u8],
            flags: u32,
        ) -> v2::Result<()> {
            let skip = flags & soulshale_abi::v2::network::packet_send::SKIP_LISTENERS != 0;
            self.received
                .lock()
                .unwrap()
                .push((player.to_u128(), body.to_vec(), skip));
            Ok(())
        }

        fn send_plugin_message(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &str,
            _: &[u8],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_scheduler,
        soulshale_abi::v2::scheduler,
        global,
        v2::SchedulerGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_scoreboard,
        soulshale_abi::v2::scoreboard,
        global,
        v2::ScoreboardGlobal,
        FakeServer
    );
    impl v2::ServerGlobal for FakeServer {
        fn next_entity_id(&self, _: &v2::Caller<'_>) -> v2::Result<i32> {
            Err(v2::Error::unsupported())
        }
        fn frozen_ticks_to_run(&self, _: &v2::Caller<'_>) -> v2::Result<i32> {
            Err(v2::Error::unsupported())
        }
        fn set_max_players(&self, _: &v2::Caller<'_>, _: i32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_pause_when_empty(&self, _: &v2::Caller<'_>, _: i32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_respawn_world(
            &self,
            _: &v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn update_resources(&self, _: &v2::Caller<'_>) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }

        fn broadcast(&self, _: &v2::Caller<'_>, _: Text<'_>) -> v2::Result<()> {
            Ok(())
        }

        fn stats(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::server::ServerStats> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_motd(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_plugin_host::Text<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_set(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &soulshale_abi::v2::server::AccessEntry,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_get(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: soulshale_abi::Uuid,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_list(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }

        fn tick_state(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_pause_allowed(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn save_players(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn whitelist_enforced(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_whitelist_enforced(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn spawn_protection(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_spawn_protection(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn respawn_world(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::WorldHandle> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn maintenance(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_maintenance(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn schedule_restart(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn cancel_restart(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn start_backup(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn start_pregen(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
            _: i32,
            _: i32,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn cancel_pregen(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn vanished(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::Uuid,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_vanished(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::Uuid,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn tick_times(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn for<'a> FnMut(&'a i64),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_worlds,
        soulshale_abi::v2::worlds,
        global,
        v2::WorldsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_ai,
        soulshale_abi::v2::ai,
        read,
        v2::AiRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_loot,
        soulshale_abi::v2::loot,
        read,
        v2::LootRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_raids,
        soulshale_abi::v2::raids,
        read,
        v2::RaidsRead,
        FakeWorld
    );
    impl v2::RaidsWrite for FakeWorld {}
    impl v2::CommandsWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_bossbars,
        soulshale_abi::v2::bossbars,
        read,
        v2::BossBarsRead,
        FakeWorld
    );
    impl v2::BossBarsWrite for FakeWorld {}
    impl v2::AiWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_blocks,
        soulshale_abi::v2::blocks,
        read,
        v2::BlocksRead,
        FakeWorld
    );
    impl v2::BlocksWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_chunks,
        soulshale_abi::v2::chunks,
        read,
        v2::ChunksRead,
        FakeWorld
    );
    impl v2::ChunksWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_entities,
        soulshale_abi::v2::entities,
        read,
        v2::EntitiesRead,
        FakeWorld
    );
    impl v2::EntitiesWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_inventories,
        soulshale_abi::v2::inventories,
        global,
        v2::InventoriesGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_inventories,
        soulshale_abi::v2::inventories,
        read,
        v2::InventoriesRead,
        FakeWorld
    );
    impl v2::InventoriesWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_players,
        soulshale_abi::v2::players,
        read,
        v2::PlayersRead,
        FakeWorld
    );
    impl v2::PlayersWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_recipes,
        soulshale_abi::v2::recipes,
        read,
        v2::RecipesRead,
        FakeWorld
    );
    impl v2::RecipesWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_advancements,
        soulshale_abi::v2::advancements,
        read,
        v2::AdvancementsRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_advancements,
        soulshale_abi::v2::advancements,
        global,
        v2::AdvancementsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_recipes,
        soulshale_abi::v2::recipes,
        global,
        v2::RecipesGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_worlds,
        soulshale_abi::v2::worlds,
        read,
        v2::WorldsRead,
        FakeWorld
    );
    impl v2::WorldsWrite for FakeWorld {}

    impl Owned for FakeWorld {
        fn handle(&self) -> WorldHandle {
            WorldHandle {
                index: 0,
                generation: 0,
            }
        }

        fn owns(&self, _subject: &Subject) -> bool {
            true
        }
    }
}
