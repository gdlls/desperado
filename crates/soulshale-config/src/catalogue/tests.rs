use super::*;
use crate::rule::{AntiXrayMode, GeneratorEngine};
use crate::{Profile, RuleSet};

/// Only `performance` (and `crowd`, which builds on it) gives up the tick-exact redstone
/// wire: `paper` and `spigot` follow their servers' defaults, `technical` needs Vanilla's
/// update order.
#[test]
fn redstone_wire_by_profile() {
    for profile in Profile::ALL {
        let expected = if matches!(profile, Profile::Performance | Profile::Crowd) {
            RedstoneImplementation::AlternateCurrent
        } else {
            RedstoneImplementation::Vanilla
        };
        let rules = ServerRules::for_profile(profile);
        assert_eq!(rules.redstone.implementation, expected, "{profile}");
    }
}

/// Named plugin generators: parsed into the registered name and the id, and malformed
/// values refused when the configuration is read.
#[test]
fn plugin_generators_are_parsed_and_checked() {
    use crate::{Config, EnvOverrides, ServerProperties, plugin_generator};
    assert_eq!(
        plugin_generator("plugin:terra:overworld"),
        Some(Ok(("terra", "overworld")))
    );
    assert_eq!(plugin_generator("plugin:terra"), Some(Ok(("terra", ""))));
    assert_eq!(
        plugin_generator("bukkit:VoidGen:x"),
        Some(Ok(("bukkit", "VoidGen:x")))
    );
    assert!(matches!(plugin_generator("plugin:"), Some(Err(_))));
    assert!(matches!(plugin_generator("plugin:a/b"), Some(Err(_))));
    assert!(matches!(plugin_generator("bukkit::x"), Some(Err(_))));
    assert_eq!(plugin_generator("minecraft:overworld"), None);
    let config = |text: &str| {
        Config::from_parts(
            ServerProperties::default(),
            text.parse().unwrap(),
            &EnvOverrides::from_vars([]),
        )
    };
    let ok = config("[worlds.\"minecraft:overworld\".generation]\ngenerator = \"plugin:terra\"\n")
        .unwrap();
    let rules = ok.world_rules("minecraft:overworld");
    assert_eq!(rules.generation.generator, "plugin:terra");
    assert_eq!(rules.generation.engine, GeneratorEngine::Exact);
    assert_eq!(
        ok.world_rules("minecraft:the_nether").generation.generator,
        ""
    );
    assert!(config("[generation]\ngenerator = \"flat\"\n").is_err());
    assert!(config("[generation]\nengine = \"fast\"\n").is_err());
    assert!(config("[extra-worlds.farm]\ngenerator = \"bukkit:\"\n").is_err());
    let farm = config("[extra-worlds.farm]\ngenerator = \"bukkit:Iris:x\"\n").unwrap();
    assert_eq!(farm.extra_worlds[0].generator, "bukkit:Iris:x");
}

/// `performance` builds on `paper`: a rule without a `performance` value takes the `paper`
/// value, then the `vanilla` one; its own values win.
#[test]
fn performance_falls_back_to_paper() {
    let (vanilla, paper, performance) = (
        WorldRules::for_profile(Profile::Vanilla),
        WorldRules::for_profile(Profile::Paper),
        WorldRules::for_profile(Profile::Performance),
    );
    // Only `paper` sets these.
    assert!(vanilla.exploits.tnt_duplication);
    assert!(!paper.exploits.tnt_duplication);
    assert_eq!(performance.exploits, paper.exploits);
    assert_eq!(performance.anti_xray.engine_mode, AntiXrayMode::Hide);
    assert!(
        ServerRules::for_profile(Profile::Performance)
            .commands
            .bukkit_commands
    );
    // Neither sets it: `vanilla`.
    assert_eq!(
        performance.spawning.creature_interval,
        vanilla.spawning.creature_interval
    );
    // `performance` sets its own.
    assert_eq!(paper.spawning.monster_cap, VanillaOr::Vanilla);
    assert_eq!(performance.spawning.monster_cap, VanillaOr::Value(50));
    assert!(paper.region_threading.enabled && performance.region_threading.enabled);
    assert!(!vanilla.region_threading.enabled);
    assert!(
        !WorldRules::for_profile(Profile::Spigot)
            .region_threading
            .enabled
    );
    assert!(
        !WorldRules::for_profile(Profile::Technical)
            .region_threading
            .enabled
    );
    // `crowd` builds on `performance`, so on `paper` as well.
    let crowd = WorldRules::for_profile(Profile::Crowd);
    assert_eq!(crowd.exploits, paper.exploits);
    assert_eq!(crowd.spawning, performance.spawning);
    assert_eq!(crowd.distances, performance.distances);
}

/// The spawn intervals and the simulation distance deviate only in `performance`.
#[test]
fn spawn_intervals_and_simulation_distance_by_profile() {
    for profile in [Profile::Vanilla, Profile::Paper] {
        let rules = WorldRules::for_profile(profile);
        let s = &rules.spawning;
        assert_eq!(
            [
                s.monster_interval,
                s.creature_interval,
                s.ambient_interval,
                s.axolotls_interval,
                s.underground_water_creature_interval,
                s.water_creature_interval,
                s.water_ambient_interval,
            ],
            [1, 400, 1, 1, 1, 1, 1],
            "{profile}"
        );
        assert_eq!(rules.distances.simulation_distance, VanillaOr::Vanilla);
    }
    let rules = WorldRules::for_profile(Profile::Performance);
    assert_eq!(rules.spawning.ambient_interval, 20);
    assert_eq!(rules.spawning.water_ambient_interval, 10);
    assert_eq!(rules.distances.simulation_distance, VanillaOr::Value(8));
}
