use super::*;
use crate::{Config, EnvOverrides};

fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }
}

#[test]
fn property_vars_skip_empty_and_keep() {
    let found = property_vars(vars(&[
        ("SOULSHALE_DIFFICULTY", "default"),
        ("SOULSHALE_WHITE_LIST", "default"),
        ("SOULSHALE_MAX_PLAYERS", ""),
        ("SOULSHALE_MOTD", "default"),
        ("SOULSHALE_HARDCORE", "false"),
    ]));
    assert_eq!(found.len(), 2);
    assert!(found.contains(&("motd", "default".to_owned())));
    assert!(found.contains(&("hardcore", "false".to_owned())));
}

#[test]
fn properties_report_replaced_file_values() {
    let file = ServerProperties::from_map(
        &[
            ("difficulty", "hard"),
            ("max-players", "20"),
            ("motd", "Hello"),
            ("rcon.password", "secret"),
            ("server-port", "25566"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect(),
    );
    let set: Vec<(&'static str, String)> = vec![
        ("difficulty", "easy".to_owned()),
        ("max-players", "50".to_owned()),
        ("motd", "Hello".to_owned()),
        ("rcon.password", "other".to_owned()),
        ("server-port", "25565".to_owned()),
    ];
    let (effective, report) = apply_properties(&file, &set);
    assert_eq!(effective.max_players, 50);
    assert_eq!(effective.server_port, 25565);
    let lines: Vec<(&str, &str, &str, bool)> = report
        .iter()
        .map(|o| {
            (
                o.key.as_str(),
                o.value.as_str(),
                o.file_value.as_str(),
                o.default,
            )
        })
        .collect();
    assert_eq!(
        lines,
        vec![
            ("difficulty", "easy", "hard", true),
            ("max-players", "50", "20", false),
            ("rcon.password", "<redacted>", "<redacted>", false),
        ]
    );
    assert!(
        report[0]
            .to_string()
            .contains("SOULSHALE_DIFFICULTY=\"easy\" (the default)")
    );
    assert_eq!(apply_properties(&file, &[]).1, Vec::new());
}

fn build(toml: &str, env: &[(&str, &str)]) -> (Config, Vec<Override>) {
    let env = EnvOverrides::from_vars(env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())));
    match Config::build(ServerProperties::default(), toml.parse().unwrap(), &env) {
        Ok(built) => built,
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn profile_of_the_file_wins_over_keep_and_is_reported() {
    let (config, report) = build("profile = \"vanilla\"\n", &[("SOULSHALE_PROFILE", KEEP)]);
    assert_eq!(config.profile, Profile::Vanilla);
    assert_eq!(report, Vec::new());

    let (config, report) = build("profile = \"vanilla\"\n", &[("SOULSHALE_PROFILE", "paper")]);
    assert_eq!(config.profile, Profile::Paper);
    assert_eq!(report.len(), 1);
    assert_eq!(
        (
            report[0].key.as_str(),
            report[0].file_value.as_str(),
            report[0].default
        ),
        ("profile", "vanilla", true)
    );
}

#[test]
fn rules_report_only_replaced_file_values() {
    let toml = "profile = \"paper\"\n\
                [performance.budget]\ncpu = 2.0\n\
                [exploits]\ntnt-duplication = true\n\
                [worlds.\"minecraft:the_nether\".exploits]\ncarpet-duplication = true\n";
    let (_, report) = build(
        toml,
        &[
            ("SOULSHALE_PERFORMANCE__BUDGET__CPU", "4"),
            ("SOULSHALE_EXPLOITS__TNT_DUPLICATION", "true"),
            ("SOULSHALE_EXPLOITS__CARPET_DUPLICATION", "false"),
            ("SOULSHALE_EXPLOITS__RAIL_DUPLICATION", "true"),
        ],
    );
    let mut lines: Vec<(&str, &str, &str, bool)> = report
        .iter()
        .map(|o| {
            (
                o.key.as_str(),
                o.value.as_str(),
                o.file_value.as_str(),
                o.default,
            )
        })
        .collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        vec![
            ("performance.budget.cpu", "4.0", "2.0", false),
            (
                "worlds.\"minecraft:the_nether\".exploits.carpet-duplication",
                "false",
                "true",
                true
            ),
        ]
    );
}
