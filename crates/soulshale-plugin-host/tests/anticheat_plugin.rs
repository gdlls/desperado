//! Builds the 1.x anti-cheat test plugin (`crates/soulshale-plugin-host/tests/v1/anticheat`) as a real `cdylib` and
//! drives the anti-cheat interface of ABI 1.28 through the C ABI: transactions put around a
//! knockback for the pushed player only and answered through the packet tap (and never seen
//! by anyone else), the timer check on movement packets as they arrive, a ground claim in the
//! air caught with `collide_move`, and a hit beyond the reach caught with `player_state`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use soulshale_abi::{self as abi, move_flag};
use soulshale_plugin_host::{
    GameEvent, Location, PluginHost, Sender, ServerHost, Settings, loader,
};
use soulshale_protocol::frame::encode_body;
use soulshale_protocol::packets::play::clientbound::{Ping, SetEntityMotion};
use soulshale_protocol::packets::play::serverbound::{MoveFlags, MovePlayerPos, Pong};
use soulshale_protocol::tap::{Around, Peer, Verdict};
use soulshale_protocol::types::LpVec3;
use soulshale_protocol::{Decode, Direction, Packet, Reader, State};

const ALEX: u128 = 0x069a_79f4_44e9_4726_a5be_fca9_0e38_aaf5;
const STEVE: u128 = 0x8667_ba71_b85a_4004_af54_457a_9734_eed7;
/// Alex's entity id on its client.
const ALEX_ID: i32 = 42;

#[derive(Default)]
struct FakeServer {
    messages: Mutex<Vec<String>>,
    kicks: Mutex<Vec<u128>>,
}

impl ServerHost for FakeServer {
    fn player_world(&self, _: u128) -> Option<u32> {
        Some(0)
    }

    fn is_operator(&self, _: u128) -> bool {
        true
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

/// A world of air above a floor at y = 64: Alex stands at the origin, Steve 5 blocks away.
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
        .args([
            "build",
            "-q",
            "-p",
            "soulshale-v1-anticheat",
            "--target-dir",
        ])
        .arg(&target)
        .status()
        .expect("run cargo");
    assert!(status.success(), "building the example plugin failed");
    target
        .join("debug")
        .join(loader::library_file("soulshale_v1_anticheat"))
}

fn peer(player: u128) -> Peer {
    Peer {
        connection: 7,
        player,
        address: None,
    }
}

fn ping_id(body: &[u8]) -> i32 {
    let mut reader = Reader::new(body);
    assert_eq!(reader.varint().unwrap(), Ping::ID, "a ping");
    Ping::decode(&mut reader).unwrap().id
}

fn place(x: f64, y: f64) -> Location {
    Location {
        world: 0,
        pos: [x, y, 0.0],
        yaw: -90.0,
        pitch: 0.0,
    }
}

fn event(kind: u32, from: Location, to: Location, flags: u32) -> GameEvent<'static> {
    GameEvent {
        kind,
        cancelled: false,
        world: 0,
        entity: ALEX,
        entity_type: "minecraft:player",
        other: 0,
        other_type: "",
        source: 0,
        player: ALEX,
        cause: 0,
        key: "",
        pos: [0; 3],
        state: "",
        from,
        to,
        item: "",
        other_item: "",
        text: "",
        amount: 0.0,
        value: 0,
        extra: 0,
        flags,
        item_out: None,
        text_out: None,
    }
}

#[test]
fn anticheat_plugin_uses_transactions_and_the_servers_physics() {
    let library = build_example();
    let dir = std::env::temp_dir().join(format!("soulshale-anticheat-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("plugins/anticheat");
    std::fs::create_dir_all(&package).unwrap();
    for file in ["plugin.toml", "config.toml"] {
        std::fs::copy(
            root()
                .join("crates/soulshale-plugin-host/tests/v1/anticheat")
                .join(file),
            package.join(file),
        )
        .unwrap();
    }
    std::fs::copy(&library, package.join(library.file_name().unwrap())).unwrap();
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
    assert_eq!(host.plugins(), ["anticheat"]);
    let server = Arc::new(FakeServer::default());
    host.set_server(Arc::clone(&server) as Arc<dyn ServerHost>);
    let mut dispatcher = soulshale_command::Dispatcher::<u32>::new();
    host.register_commands(&mut dispatcher, |n| n);
    let status = dispatcher
        .find(&["anticheat"])
        .and_then(|node| dispatcher.node(node).unwrap().command)
        .expect("/anticheat exists");
    host.enable_all(&mut soulshale_plugin_host::NoWorlds);
    let tap = Arc::clone(host.packet_tap());
    host.player_join(&mut FakeWorld, ALEX, "Alex", "\"Alex joined the game\"");

    // With a transaction handler the tap looks at pings and pongs; at nothing else new.
    assert!(tap.wants(Direction::Clientbound, State::Play, Ping::ID));
    assert!(tap.wants(Direction::Serverbound, State::Play, Pong::ID));
    assert!(tap.wants(Direction::Clientbound, State::Play, SetEntityMotion::ID));

    // A knockback for Alex is put between two transactions, for Alex only.
    let push = encode_body(&SetEntityMotion {
        entity_id: ALEX_ID,
        movement: LpVec3::default(),
    });
    let mut around = Around::default();
    assert_eq!(
        tap.clientbound_around(peer(ALEX), State::Play, &push, true, &mut around),
        Verdict::Pass
    );
    let ([before], [after]) = (around.before.as_slice(), around.after.as_slice()) else {
        panic!("one transaction on each side, got {around:?}");
    };
    let (before, after) = (ping_id(before), ping_id(after));
    assert!(before >= abi::transaction_id::FIRST && after > before);
    let mut around = Around::default();
    let push_other = encode_body(&SetEntityMotion {
        entity_id: ALEX_ID + 1,
        movement: LpVec3::default(),
    });
    tap.clientbound_around(peer(ALEX), State::Play, &push_other, true, &mut around);
    assert!(around.is_empty(), "another entity's velocity stays alone");
    // A transaction passes the tap on its way out: the connection times it there.
    let ping = encode_body(&Ping { id: after });
    assert_eq!(
        tap.clientbound(peer(ALEX), State::Play, &ping, true),
        Verdict::Pass
    );

    // The answers go to the plugin and nowhere else; a pong of another id passes.
    for id in [before, after] {
        let pong = encode_body(&Pong { id });
        assert_eq!(
            tap.serverbound(peer(ALEX), State::Play, &pong),
            Verdict::Drop
        );
    }
    let foreign = encode_body(&Pong { id: 5 });
    assert_eq!(
        tap.serverbound(peer(ALEX), State::Play, &foreign),
        Verdict::Pass
    );
    let alex = Sender {
        kind: abi::sender::PLAYER,
        player: Some(ALEX),
        world: Some(0),
        pos: [0.0; 3],
    };
    assert_eq!(
        host.execute_command(status, &alex, "anticheat", &[], None),
        Some(1)
    );
    {
        let messages = server.messages.lock().unwrap();
        assert!(
            messages
                .iter()
                .any(|m| m.contains("Alex: Java") && m.contains(" ms,") && m.contains("timer 0")),
            "the round trip arrived: {messages:?}"
        );
    }

    // Timer: 30 movement packets at once, far faster than one per 50 ms.
    let step = encode_body(&MovePlayerPos {
        x: 0.0,
        y: 64.0,
        z: 0.0,
        flags: MoveFlags {
            on_ground: true,
            horizontal_collision: false,
        },
    });
    let cancelled = (0..30)
        .filter(|_| tap.serverbound(peer(ALEX), State::Play, &step) == Verdict::Drop)
        .count();
    assert!(
        cancelled >= 20,
        "the timer check cancels the burst: {cancelled}"
    );

    // The knockback's moves are over: a ground claim two blocks above the floor is set back.
    for _ in 0..40 {
        let mut walk = event(
            abi::event::PLAYER_MOVE,
            place(0.0, 64.0),
            place(0.1, 64.0),
            move_flag::ON_GROUND,
        );
        host.game_event(Some(&mut FakeWorld), &mut walk);
        assert!(!walk.cancelled, "walking on the floor passes");
    }
    let mut spoof = event(
        abi::event::PLAYER_MOVE,
        place(0.0, 66.5),
        place(0.0, 66.0),
        move_flag::ON_GROUND,
    );
    host.game_event(Some(&mut FakeWorld), &mut spoof);
    assert!(spoof.cancelled, "the ground claim in the air is set back");

    // Steve's box is 4.7 blocks from Alex's eyes: beyond the reach.
    let mut hit = event(
        abi::event::PLAYER_ATTACK_ENTITY,
        place(0.0, 64.0),
        place(0.0, 64.0),
        0,
    );
    hit.other = STEVE;
    host.game_event(Some(&mut FakeWorld), &mut hit);
    assert!(hit.cancelled, "the hit beyond the reach is cancelled");
    assert!(
        server.kicks.lock().unwrap().is_empty(),
        "kick-at 0 never kicks"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

mod v2_fakes {
    //! The ABI 2 side of the fakes.

    use soulshale_abi::v2::entities::prop;
    use soulshale_abi::v2::players::{ClientInfo, PlayerInfo, PlayerState};
    use soulshale_abi::v2::{Location, Str, Uuid, Value, Vec3, WorldHandle, key, value_tag};
    use soulshale_abi::{self as abi};
    use soulshale_plugin_host::Text;
    use soulshale_plugin_host::v2::{self, Owned, Subject};

    use super::{ALEX, ALEX_ID, FakeServer, FakeWorld, STEVE};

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
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_network,
        soulshale_abi::v2::network,
        global,
        v2::NetworkGlobal,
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
            (player.to_u128() == super::ALEX)
                .then(|| "Alex".to_owned())
                .ok_or_else(|| v2::Error::not_found("offline"))
        }
        fn info(&self, _: &v2::Caller<'_>, _: Uuid) -> v2::Result<PlayerInfo> {
            Ok(PlayerInfo {
                size: abi::size_of::<PlayerInfo>(),
                world: WorldHandle {
                    index: 0,
                    generation: 0,
                },
                game_mode: abi::game_mode::SURVIVAL,
                op_level: 4,
                ping: 0,
            })
        }
        fn client(
            &self,
            _: &v2::Caller<'_>,
            _: Uuid,
            out: &mut dyn FnMut(&ClientInfo),
        ) -> v2::Result<()> {
            out(&ClientInfo {
                size: abi::size_of::<ClientInfo>(),
                edition: 0,
                protocol: soulshale_protocol::PROTOCOL_VERSION,
                flags: 0,
                input_mode: 0,
                device_os: 0,
                version: abi::Str::new(soulshale_protocol::VERSION_ID),
                brand: abi::Str::new("vanilla"),
                address: abi::Str::new(""),
                virtual_host: abi::Str::new(""),
            });
            Ok(())
        }
        fn send_message(&self, _: &v2::Caller<'_>, _: Uuid, text: Text<'_>) -> v2::Result<()> {
            let (Text::Plain(s) | Text::Json(s)) = text;
            self.messages
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(s.to_owned());
            Ok(())
        }
        fn kick(&self, _: &v2::Caller<'_>, player: Uuid, _: Text<'_>) -> v2::Result<()> {
            self.kicks
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(player.to_u128());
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
    impl v2::EntitiesRead for FakeWorld {
        fn get(&self, entity: Uuid, p: u32) -> v2::Result<Value> {
            let f = match (entity.to_u128(), p) {
                (ALEX, prop::NETWORK_ID) => f64::from(ALEX_ID),
                (_, prop::WIDTH) => 0.6,
                (_, prop::HEIGHT) => 1.8,
                _ => return Err(v2::Error::not_found("no such property")),
            };
            Ok(Value {
                tag: value_tag::FLOAT,
                i: 0,
                f,
                v: Vec3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                uuid: Uuid::NIL,
                key: key::NONE,
                text: Str::new(""),
            })
        }

        fn location(&self, entity: Uuid) -> v2::Result<Location> {
            let x = if entity.to_u128() == STEVE { 5.0 } else { 0.0 };
            Ok(Location {
                world: self.handle(),
                pos: Vec3 { x, y: 64.0, z: 0.0 },
                yaw: 0.0,
                pitch: 0.0,
            })
        }

        fn kind(&self, _: soulshale_abi::Uuid) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn near(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::Vec3,
            _: f64,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn in_box(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::v2::Aabb,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::entities::EntityInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn name(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn passengers(
            &self,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn vehicle(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::Uuid> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn attribute(
            &self,
            _: soulshale_abi::Uuid,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::entities::AttributeValue>
        {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn modifiers(
            &self,
            _: soulshale_abi::Uuid,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::entities::AttributeModifier),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn nbt(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn data(
            &self,
            _: soulshale_abi::Uuid,
            _: &str,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::DataValue),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn data_keys(
            &self,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Str),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn viewers(
            &self,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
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
    impl v2::PlayersRead for FakeWorld {
        fn sent_chunks(&self, _: Uuid, _: &mut dyn FnMut(&i64)) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }

        fn cooldown(&self, _: Uuid, _: &str) -> v2::Result<i32> {
            Err(v2::Error::unsupported())
        }

        fn state(&self, _: Uuid) -> v2::Result<PlayerState> {
            let v = |x, y, z| abi::Vec3 { x, y, z };
            Ok(PlayerState {
                size: abi::size_of::<PlayerState>(),
                flags: abi::player_flag::ON_GROUND,
                pos: v(0.0, 64.0, 0.0),
                bounds: abi::Aabb {
                    min: v(-0.3, 64.0, -0.3),
                    max: v(0.3, 65.8, 0.3),
                },
                velocity: v(0.0, 0.0, 0.0),
                // Looking towards +X, at Steve.
                yaw: -90.0,
                pitch: 0.0,
                fall_distance: 0.0,
                attack_strength: 1.0,
                input: 0,
                teleport_id: -1,
            })
        }

        fn statistic(
            &self,
            _: soulshale_abi::Uuid,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn advancement_done(
            &self,
            _: soulshale_abi::Uuid,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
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

mod v2_world_fakes {
    //! The movement queries of the fake world in ABI 2: air above a floor at y = 64.

    use soulshale_abi::v2::worlds::{MoveQuery, MoveResult, move_flag};
    use soulshale_abi::v2::{Aabb, Vec3, WorldHandle};
    use soulshale_plugin_host::v2::{self, Result};

    use super::FakeWorld;

    impl v2::WorldsRead for FakeWorld {
        fn poi(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::BlockPos,
            _: i32,
            _: u32,
            _: &mut dyn FnMut(&soulshale_abi::v2::worlds::PoiHit),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn clock(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::ClockInfo> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn prop(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: u32,
        ) -> v2::Result<soulshale_abi::v2::Value> {
            Err(v2::Error::unsupported())
        }

        fn plugin_data(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: u32,
            _: i32,
            _: i32,
        ) -> v2::Result<Vec<u8>> {
            Err(v2::Error::unsupported())
        }

        fn game_time(&self, _: WorldHandle) -> Result<i64> {
            Ok(0)
        }

        fn sky_darken(&self, _: WorldHandle) -> Result<i32> {
            Ok(0)
        }

        fn box_check(&self, _: WorldHandle, _: Aabb, _: u32) -> Result<u32> {
            Ok(0)
        }

        fn collide_move(&self, _: WorldHandle, q: &MoveQuery) -> Result<MoveResult> {
            let Vec3 { x, y, z } = q.movement;
            // The floor's top is y = 64.
            let (movement, flags) = if q.bounds.min.y + y < 64.0 {
                (
                    Vec3 {
                        x,
                        y: 64.0 - q.bounds.min.y,
                        z,
                    },
                    move_flag::COLLIDED_Y | move_flag::ON_GROUND,
                )
            } else {
                (q.movement, 0)
            };
            Ok(MoveResult {
                size: 0,
                flags,
                movement,
            })
        }

        fn spawn(
            &self,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::Location> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn border(
            &self,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::BorderInfo> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn raytrace(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: &soulshale_abi::v2::worlds::RaySpec,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::RayHit> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn collision_boxes(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::v2::Aabb,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::Aabb),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }

        fn spawn_limit(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn ticks_per_spawn(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn spawn_flags(
            &self,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn bonus_chest(
            &self,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn dragon_fight(
            &self,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::DragonFightInfo> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }

        fn locate_biome(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: &soulshale_abi::v2::worlds::BiomeSearch,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::worlds::BiomeHit> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
}
