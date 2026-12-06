//! Builds the 1.x test plugin (`crates/soulshale-plugin-host/tests/v1/hello`) as a real `cdylib` and runs it through
//! the C ABI: validation and `load`, its command in a Brigadier tree with suggestions, the join
//! event with persistent data and the action bar, login, interaction and death events, a
//! periodic background task, the `chunk-generator` slot and a development reload that keeps its
//! state. ABI 1.5: the join message, scoreboard, boss bar, sound, particles and MOTD, player
//! properties, effects, items and entity spawning from tasks, `Vec3` arguments, plugin
//! messages, advancements, plugin events with `ignore_cancelled`, services, permission
//! defaults and saving the config. ABI 1.6: a plugin menu with a click event and item
//! persistent data, entity names, attribute modifiers, a plugin goal, the retired callback of
//! an entity task, a ray trace and the experience of drops.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use soulshale_base::ChunkPos;
use soulshale_chunk::slots::{
    ChunkGeneratorProvider, ChunkStatus, FlatGeneratorProvider, Neighbours, WorldInfo,
};
use soulshale_command::Dispatcher;
use soulshale_data::block::BlockId;
use soulshale_nbt::{Compound, Tag};
use soulshale_plugin_host::{
    Arg, ArgValue, GameEvent, InteractTarget, NewText, PluginGoal, PluginHost, Sender, ServerHost,
    Settings, loader,
};

const PLAYER: u128 = 0x069a_79f4_44e9_4726_a5be_fca9_0e38_aaf5;

#[derive(Default)]
struct FakeServer {
    messages: Mutex<Vec<(u128, String)>>,
    action_bars: Mutex<Vec<String>>,
    online_calls: AtomicUsize,
    /// Everything else the plugin did, as debug text.
    calls: Mutex<Vec<String>>,
}

impl FakeServer {
    fn record(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }

    fn called(&self, prefix: &str) -> Vec<String> {
        let calls = self.calls.lock().unwrap();
        calls
            .iter()
            .filter(|c| c.starts_with(prefix))
            .cloned()
            .collect()
    }
}

impl ServerHost for FakeServer {
    fn player_world(&self, player: u128) -> Option<u32> {
        (player == PLAYER).then_some(0)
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

/// A world holding the player's persistent data, recording what plugins change.
#[derive(Default)]
struct FakeWorld {
    data: Compound,
    changes: Vec<String>,
    goals: Vec<PluginGoal>,
    menu_items: String,
}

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
        .args(["build", "-q", "-p", "soulshale-v1-hello", "--target-dir"])
        .arg(&target)
        .status()
        .expect("run cargo");
    assert!(status.success(), "building the example plugin failed");
    target
        .join("debug")
        .join(loader::library_file("soulshale_v1_hello"))
}

fn world(dimension: &str) -> WorldInfo {
    WorldInfo {
        dimension: dimension.to_owned(),
        dir: PathBuf::new(),
        min_y: -64,
        height: 384,
        seed: 0,
        has_sky_light: true,
        biomes: Arc::from(vec!["minecraft:plains".to_owned()]),
        default_biome: 0,
        air: 0,
    }
}

/// Chunk facts: only air matters for writing blocks.
fn install_facts() {
    use soulshale_chunk::facts;
    let flags: Vec<u8> = (0..soulshale_data::block::STATE_COUNT)
        .map(|i| {
            if i == 0 {
                facts::AIR
            } else {
                facts::BLOCKS_MOTION
            }
        })
        .collect();
    facts::install(facts::Tables {
        block_flags: Box::leak(flags.into_boxed_slice()),
        biome_count: 1,
    });
}

#[test]
fn example_plugin_runs_through_the_abi() {
    install_facts();
    let library = build_example();
    let dir = std::env::temp_dir().join(format!("soulshale-plugin-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let package = dir.join("plugins/hello");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::copy(
        root().join("crates/soulshale-plugin-host/tests/v1/hello/plugin.toml"),
        package.join("plugin.toml"),
    )
    .unwrap();
    std::fs::copy(&library, package.join(library.file_name().unwrap())).unwrap();
    let config = std::fs::read_to_string(
        root().join("crates/soulshale-plugin-host/tests/v1/hello/config.toml"),
    )
    .unwrap()
    .replace("enabled = false", "enabled = true")
    .replace("refuse = \"\"", "refuse = \"Herobrine\"");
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
    assert_eq!(host.plugins(), ["hello"]);
    let server = Arc::new(FakeServer::default());
    host.set_server(Arc::clone(&server) as Arc<dyn ServerHost>);

    let mut dispatcher = Dispatcher::<u32>::new();
    host.register_commands(&mut dispatcher, |n| n);
    let hello = dispatcher.find(&["hello"]).expect("/hello is in the tree");
    let hello_command = dispatcher.node(hello).unwrap().command.unwrap();
    let name = dispatcher.child(hello, "name").unwrap();
    let name_node = dispatcher.node(name).unwrap();
    let (name_command, provider) = (name_node.command.unwrap(), name_node.suggests.unwrap());

    host.enable_all(&mut soulshale_plugin_host::NoWorlds);
    // Enabling creates the objective (shown in the player list), the boss bar and the MOTD.
    assert_eq!(
        server.called("scoreboard"),
        [
            "scoreboard GetScore { objective: \"hello_joins\", holder: \"#check\" }",
            "scoreboard AddObjective { name: \"hello_joins\", criteria: \"dummy\", display: Json(\"{\\\"text\\\":\\\"Joins\\\",\\\"color\\\":\\\"gold\\\"}\") }",
            "scoreboard Display { slot: 0, objective: Some(\"hello_joins\") }",
        ]
    );
    assert_eq!(
        server.called("bossbar").len(),
        2,
        "{:?}",
        server.called("bossbar")
    );
    assert!(server.called("bossbar")[0].contains("hello:welcome"));
    assert_eq!(
        server.called("motd"),
        ["motd Plain(\"A Soulshale server with Hello\")"]
    );
    let mut overworld = FakeWorld::default();
    let joined = host.player_join(&mut overworld, PLAYER, "Alex", "\"Alex joined the game\"");
    assert!(
        matches!(&joined, Some(NewText::Json(m)) if m.contains("Alex joined the fun")),
        "{joined:?}"
    );
    assert!(
        server
            .called("scoreboard SetScore")
            .first()
            .is_some_and(|c| c.contains("value: 1")),
        "{:?}",
        server.called("scoreboard")
    );
    assert!(server.called("bossbar Player").len() == 1);
    assert_eq!(
        server.called("sound"),
        ["sound minecraft:entity.player.levelup"]
    );
    let sender = Sender {
        kind: soulshale_abi::sender::CONSOLE,
        player: Some(PLAYER),
        world: Some(0),
        pos: [0.0; 3],
    };
    assert_eq!(
        host.execute_command(hello_command, &sender, "hello", &[], None),
        Some(1)
    );
    let steve = [Arg {
        name: "name".into(),
        value: ArgValue::Text("Steve".into()),
    }];
    assert_eq!(
        host.execute_command(name_command, &sender, "hello Steve", &steve, None),
        Some(2)
    );
    assert_eq!(host.suggest(provider, &sender, &[], ""), ["Alex"]);
    let messages: Vec<String> = server
        .messages
        .lock()
        .unwrap()
        .iter()
        .map(|(_, m)| m.clone())
        .collect();
    assert!(
        messages[0].contains("Welcome to Soulshale, Alex!"),
        "{messages:?}"
    );
    assert!(messages[1].contains("Hello, Alex!"), "{messages:?}");
    assert!(messages[2].contains("Hello, Steve!"), "{messages:?}");

    // Persistent data: the join counter under the plugin's namespace, and the action bar.
    host.player_join(&mut overworld, PLAYER, "Alex", "");
    assert_eq!(overworld.data.get("hello:joins"), Some(&Tag::Int(2)));
    assert_eq!(
        *server.action_bars.lock().unwrap(),
        ["Visit #1", "Visit #2"]
    );

    // Login: the configured name is refused with its message, others pass untouched.
    let refused = host
        .player_login(
            7,
            "Herobrine",
            ("127.0.0.1", ""),
            soulshale_abi::login_reason::ALLOWED,
            "",
        )
        .expect("the example listens to logins");
    assert!(refused.refused);
    assert!(
        matches!(&refused.message, Some(NewText::Json(m)) if m.contains("This name is reserved.")),
        "{refused:?}"
    );
    let full = host
        .player_login(
            8,
            "Steve",
            ("127.0.0.1", ""),
            soulshale_abi::login_reason::FULL,
            "\"full\"",
        )
        .unwrap();
    assert!(full.refused && full.message.is_none());

    // Protection: fire starting is cancelled, other items are not; deaths keep the inventory.
    let block = InteractTarget {
        pos: [0, 64, 0],
        face: 1,
        state: "minecraft:stone",
        cursor: None,
    };
    assert!(!host.player_interact(
        None,
        0,
        PLAYER,
        soulshale_abi::interact::USE_ON_BLOCK,
        0,
        "minecraft:flint_and_steel",
        "",
        Some(block)
    ));
    assert!(host.player_interact(
        None,
        0,
        PLAYER,
        soulshale_abi::interact::USE_ITEM,
        0,
        "minecraft:stick",
        "",
        None
    ));
    let death = host
        .player_death(
            None,
            0,
            PLAYER,
            "minecraft:fall",
            None,
            "\"Alex fell\"",
            false,
        )
        .expect("the example listens to deaths");
    assert!(death.keep_inventory);
    assert!(
        matches!(&death.message, Some(NewText::Json(m)) if m.contains("Alex died and kept everything")),
        "{death:?}"
    );

    // `/hello treat` and `/hello pig <pos>` change the world from tasks on its owner.
    let treat = dispatcher.child(hello, "treat").unwrap();
    let treat = dispatcher.node(treat).unwrap().command.unwrap();
    assert_eq!(
        host.execute_command(treat, &sender, "hello treat", &[], None),
        Some(1)
    );
    let pig = dispatcher.child(hello, "pig").unwrap();
    let pos = dispatcher.child(pig, "pos").unwrap();
    let pig = dispatcher.node(pos).unwrap().command.unwrap();
    let at = [Arg {
        name: "pos".into(),
        value: ArgValue::Vec3([3.5, 65.0, 4.5]),
    }];
    assert_eq!(
        host.execute_command(pig, &sender, "hello pig 3.5 65 4.5", &at, None),
        Some(1)
    );
    host.run_world_tasks(&mut overworld, 0);
    let food = soulshale_abi::v2::entities::prop::PLAYER_FOOD;
    let saturation = soulshale_abi::v2::entities::prop::PLAYER_SATURATION;
    assert_eq!(
        overworld.changes,
        [
            format!("prop {food} 20"),
            format!("prop {saturation} 5"),
            "effect minecraft:speed 200".to_owned(),
            "give {id:\"minecraft:cookie\",count:1}".to_owned(),
            "spawn minecraft:pig [3.5, 65.0, 4.5] glowing=true".to_owned(),
            "name 42 Some(\"{\\\"text\\\":\\\"Homebody\\\",\\\"color\\\":\\\"light_purple\\\"}\")"
                .to_owned(),
            "modifier 42 minecraft:movement_speed hello:homebody Some((0.5, 1))".to_owned(),
            format!(
                "goal 42 priority=1 flags={}",
                soulshale_abi::goal_flag::MOVE
            ),
        ]
    );
    // The pig's goal walks it home once it is more than four blocks away.
    let goal = &overworld.goals[0];
    let mut mob = soulshale_abi::v2::ai::GoalMob {
        size: soulshale_abi::size_of::<soulshale_abi::v2::ai::GoalMob>(),
        mob: soulshale_abi::Uuid::from_u128(42),
        world: soulshale_abi::v2::WorldHandle {
            index: 0,
            generation: 0,
        },
        pos: soulshale_abi::Vec3 {
            x: 4.5,
            y: 65.0,
            z: 5.5,
        },
        yaw: 0.0,
        pitch: 0.0,
        health: 10.0,
        on_ground: 1,
        navigating: 0,
        target: soulshale_abi::Uuid::NIL,
        target_pos: soulshale_abi::Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        game_time: 0,
    };
    assert!(!goal.can_use(None, &mob));
    mob.pos.x = 20.0;
    assert!(goal.can_use(None, &mob));
    goal.start(None, &mob);
    let action = goal.tick(None, &mob);
    assert_eq!(
        action.actions,
        soulshale_abi::goal_action::MOVE | soulshale_abi::goal_action::LOOK
    );
    assert_eq!(
        (action.move_to.x, action.move_to.z, action.speed),
        (3.5, 4.5, 1.0)
    );
    // The pig is not in this fake world: its task's retired callback runs instead.
    host.run_world_tasks(&mut overworld, 1);
    assert!(
        server
            .messages
            .lock()
            .unwrap()
            .iter()
            .any(|(_, m)| m.contains("The homebody pig is gone"))
    );
    overworld.goals.clear();

    // `/hello menu` opens a plugin menu whose button is marked with item persistent data;
    // a click on it is cancelled and gives a cookie.
    let menu = dispatcher.child(hello, "menu").unwrap();
    let menu = dispatcher.node(menu).unwrap().command.unwrap();
    assert_eq!(
        host.execute_command(menu, &sender, "hello menu", &[], None),
        Some(1)
    );
    overworld.changes.clear();
    host.run_world_tasks(&mut overworld, 2);
    assert_eq!(overworld.changes, ["menu minecraft:generic_9x1"]);
    let items = overworld.menu_items.clone();
    assert!(items.starts_with("[{Slot:4b,"), "{items}");
    assert!(
        items.contains("PublicBukkitValues:{\"hello:button\":1b}"),
        "{items}"
    );
    let button = items
        .strip_prefix("[{Slot:4b,")
        .and_then(|i| i.strip_suffix(']'))
        .map(|i| format!("{{{i}"))
        .unwrap();
    let mut click = GameEvent {
        kind: soulshale_abi::event::INVENTORY_CLICK,
        entity: PLAYER,
        key: "minecraft:generic_9x1",
        item: &button,
        value: 4,
        flags: soulshale_abi::menu_flag::PLUGIN,
        ..GameEvent::default()
    };
    assert!(host.game_event(Some(&mut overworld), &mut click));
    assert!(click.cancelled);
    // Clicks in other menus are left alone.
    let mut chest = GameEvent {
        kind: soulshale_abi::event::INVENTORY_CLICK,
        entity: PLAYER,
        item: &button,
        ..GameEvent::default()
    };
    host.game_event(None, &mut chest);
    assert!(!chest.cancelled);
    host.run_world_tasks(&mut overworld, 3);
    assert_eq!(
        overworld.changes,
        [
            "menu minecraft:generic_9x1",
            "close menu",
            "give {id:\"minecraft:cookie\",count:1}"
        ]
    );

    // Mobs drop twice the experience; natural phantoms do not spawn.
    let mut drops = GameEvent {
        kind: soulshale_abi::event::ENTITY_DROPS,
        entity_type: "minecraft:zombie",
        item: "[]",
        value: 5,
        ..GameEvent::default()
    };
    host.game_event(None, &mut drops);
    assert_eq!(drops.value, 10);
    let mut phantom = GameEvent {
        kind: soulshale_abi::event::ENTITY_SPAWN,
        entity_type: "minecraft:phantom",
        cause: soulshale_abi::spawn_reason::NATURAL,
        ..GameEvent::default()
    };
    host.game_event(None, &mut phantom);
    assert!(phantom.cancelled);
    // Nobody listens to fluids: the event is not even built.
    let mut flow = GameEvent {
        kind: soulshale_abi::event::BLOCK_FLUID_FLOW,
        ..GameEvent::default()
    };
    assert!(!host.game_event(None, &mut flow));

    // `/hello look` traces a ray along the player's view.
    let look = dispatcher.child(hello, "look").unwrap();
    let look = dispatcher.node(look).unwrap().command.unwrap();
    assert_eq!(
        host.execute_command(look, &sender, "hello look", &[], None),
        Some(1)
    );
    host.run_world_tasks(&mut overworld, 4);
    assert!(
        server
            .messages
            .lock()
            .unwrap()
            .iter()
            .any(|(_, m)| m.contains("You look at minecraft:oak_log[axis=y] at 1 65 9")),
        "{:?}",
        server.messages.lock().unwrap()
    );
    assert_eq!(server.called("particle"), ["particle minecraft:heart 5"]);

    // Plugin messages on the registered channel are answered; others do not reach it.
    host.plugin_message(0, PLAYER, "hello:ping", b"abc");
    host.plugin_message(0, PLAYER, "other:ping", b"abc");
    assert_eq!(server.called("message"), ["message hello:pong abc"]);

    // Advancements and another plugin's event (skipped while cancelled).
    host.advancement_done(0, PLAYER, "minecraft:story/root", "");
    assert_eq!(
        host.fire_event("economy:payment", "economy", b"5 coins", false),
        Some(false)
    );
    assert_eq!(
        host.fire_event("economy:payment", "economy", b"6 coins", true),
        Some(true)
    );
    assert_eq!(
        host.fire_event("nobody:listens", "economy", b"", false),
        None
    );
    assert_eq!(
        server.action_bars.lock().unwrap()[3..],
        ["Well done: minecraft:story/root", "Payment: 5 coins"]
    );

    // The service other plugins call: two greetings so far.
    #[repr(C)]
    struct GreeterApi {
        size: u32,
        greetings: extern "C" fn() -> u64,
    }
    let (version, table) = host
        .service("hello:greeter")
        .expect("the example offers it");
    assert_eq!(version, 1);
    // SAFETY: the example documents this layout; its library stays loaded.
    let greeter = unsafe { &*table.cast::<GreeterApi>() };
    assert!(greeter.size as usize >= size_of::<GreeterApi>());
    assert_eq!((greeter.greetings)(), 2);

    // Permission defaults without a provider.
    assert!(!host.has_permission(PLAYER, "hello.pad", false));
    assert!(host.has_permission(PLAYER, "hello.pad", true));
    assert!(host.has_permission(PLAYER, "hello.treat", false));
    assert!(!host.has_permission(PLAYER, "other.node", false));

    // The periodic background task runs every 6000 ticks.
    let before = server.online_calls.load(Ordering::Relaxed);
    host.run_global_tasks(5999, &mut soulshale_plugin_host::NoWorlds);
    assert_eq!(server.online_calls.load(Ordering::Relaxed), before);
    host.run_global_tasks(6000, &mut soulshale_plugin_host::NoWorlds);
    host.run_global_tasks(12000, &mut soulshale_plugin_host::NoWorlds);
    assert_eq!(server.online_calls.load(Ordering::Relaxed), before + 2);

    let (id, provider) = host
        .take_chunk_generator(|| Box::new(FlatGeneratorProvider))
        .expect("the example fills the chunk-generator slot");
    assert_eq!(id, "hello");
    let overworld = world("minecraft:overworld");
    let generator = provider.create(&overworld).unwrap();
    let mut chunk = generator.new_chunk(ChunkPos::new(3, -2));
    generator.generate(
        ChunkStatus::Terrain,
        std::slice::from_mut(&mut chunk),
        &mut Neighbours::new(&mut []),
    );
    let id = |name: &str| BlockId::by_name(name).unwrap().default_state().0;
    assert_eq!(chunk.chunk.block(5, -64, 7), Some(id("minecraft:bedrock")));
    assert_eq!(chunk.chunk.block(5, 0, 7), Some(id("minecraft:stone")));
    assert_eq!(
        chunk.chunk.block(5, 64, 7),
        Some(id("minecraft:grass_block"))
    );
    assert_eq!(chunk.chunk.block(5, 65, 7), Some(0));
    // Other dimensions keep the built-in generator.
    assert!(provider.create(&world("minecraft:the_nether")).is_ok());

    // ABI 1.15: the named generator `hello` generates any world that chooses it, with the
    // world's id; one it has no generator for must not start.
    assert_eq!(host.generator_names(), ["hello"]);
    assert!(host.named_generator("terra").is_none());
    let named = host
        .named_generator("hello")
        .expect("the example registers it");
    assert_eq!(named.plugin(), "hello");
    let farm = world("minecraft:farm");
    let generator = named
        .create(&farm, "farm", "70", &FlatGeneratorProvider)
        .unwrap();
    let mut chunk = generator.new_chunk(ChunkPos::new(-1, 4));
    generator.generate(
        ChunkStatus::Terrain,
        std::slice::from_mut(&mut chunk),
        &mut Neighbours::new(&mut []),
    );
    assert_eq!(
        chunk.chunk.block(0, 70, 0),
        Some(id("minecraft:grass_block"))
    );
    assert_eq!(chunk.chunk.block(0, 71, 0), Some(0));
    assert!(
        named
            .create(&farm, "farm", "", &FlatGeneratorProvider)
            .is_ok()
    );
    let error = named
        .create(&farm, "farm", "high", &FlatGeneratorProvider)
        .err()
        .expect("no generator");
    assert!(error.contains("no generator \"high\""), "{error}");

    // A development reload keeps the state (two greetings so far).
    host.reload("hello").expect("reload");
    assert_eq!(
        host.execute_command(hello_command, &sender, "hello", &[], None),
        Some(3)
    );
    host.disable_all();
    // `disable` saved the greeting count into the config.
    let saved = std::fs::read_to_string(package.join("config.toml")).unwrap();
    assert!(saved.contains("greetings = 3"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[path = "fakes/example.rs"]
mod fakes;
