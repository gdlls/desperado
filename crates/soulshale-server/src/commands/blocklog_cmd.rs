//! The block log's commands (#668): `soulshale inspect`, `soulshale blocklog lookup|page|
//! confirm|cancel` and `soulshale rollback|restore <filters>`. Lookups and plans run on the
//! log's thread and answer a moment later; a rollback is only applied after `[Confirm]`.
//!
//! Filters: `user:<name>[,<name>]` (a cause as `#creeper`), `exclude:<name>`, `time:<2h>`
//! (`s`, `m`, `h`, `d`, `w`, combinable as `1d12h`), `radius:<blocks>|global`,
//! `action:<break|place|change|container|sign>`, `block:<id>` and `world:<world>`.

use std::fmt::Write as _;
use std::sync::Arc;
use std::time::Duration;

use soulshale_command::error::CommandError;
use soulshale_command::{Parsed, SuggestionsBuilder};
use soulshale_game::commands::{CommandId, SoulshaleOp};
use soulshale_game::player::PacketSink;
use soulshale_protocol::packets::play::clientbound::SystemChat;
use soulshale_protocol::text::style;
use soulshale_protocol::text::{ClickEvent, Component};
use soulshale_storage::blocklog::{Action, ActorMatch, Entry, Filter, block_id};

use super::Env;
use super::soulshale_cmd::{count, err, name, not_running, plain, t, value};
use super::source::CommandSource;
use crate::blocklog::{self, BlockLog, Session, lock, now_ms, plan};
use crate::global::Global;
use crate::world::WorldId;

/// Entries per page.
const PER_PAGE: usize = 8;
/// Blocks around the sender a rollback without `user:` or `radius:` covers.
const DEFAULT_RADIUS: i32 = 10;
/// How long a planned rollback waits for its confirmation.
const CONFIRM_WITHIN: Duration = Duration::from_mins(5);
/// The command that shows another page of the last lookup.
const PAGE_COMMAND: &str = "/soulshale blocklog page";

/// Runs a block log subcommand.
pub(super) fn run(
    op: SoulshaleOp,
    parsed: &Parsed<CommandId>,
    source: &CommandSource,
    env: &mut Env<'_>,
) -> Result<i32, CommandError> {
    let global = env.global;
    let log = global
        .operator
        .blocklog
        .get()
        .ok_or_else(|| err("blocklog.off", "The block log is off (blocklog.enabled)"))?;
    let filters = parsed.args.string("filters").map_or("", String::as_str);
    match op {
        SoulshaleOp::Inspect => inspect_toggle(source, global),
        SoulshaleOp::BlockLogLookup => lookup(log, source, global, filters),
        SoulshaleOp::BlockLogPage => {
            let page = super::admin_cmd::page(parsed);
            let key = source.uuid().unwrap_or(0);
            let lines = match lock(&log.sessions).get(&key) {
                Some(session) => page_lines(global, session, page),
                None => return Err(err("blocklog.nolookup", "Look something up first")),
            };
            for line in lines {
                source.send_system(global, line);
            }
            Ok(1)
        }
        SoulshaleOp::Rollback | SoulshaleOp::Restore => {
            prepare(log, source, global, filters, op == SoulshaleOp::Restore)
        }
        SoulshaleOp::BlockLogConfirm => confirm(log, source, global),
        SoulshaleOp::BlockLogCancel => {
            let key = source.uuid().unwrap_or(0);
            let had = lock(&log.sessions)
                .get_mut(&key)
                .and_then(|s| s.plan.take())
                .is_some();
            let line = if had {
                style::text(t("blocklog.cancelled", "Cancelled", vec![]))
            } else {
                style::text(t(
                    "blocklog.noplan",
                    "Nothing waits for a confirmation",
                    vec![],
                ))
            };
            source.send_system(global, line);
            Ok(1)
        }
        _ => Err(err("unknown", "Unknown subcommand")),
    }
}

fn is_player(source: &CommandSource) -> bool {
    matches!(source.kind, super::source::SourceKind::Player { .. })
}

/// `soulshale inspect`: turns inspector mode on or off for the player.
fn inspect_toggle(source: &CommandSource, global: &Global) -> Result<i32, CommandError> {
    let Some(uuid) = source.uuid().filter(|_| is_player(source)) else {
        return Err(err("blocklog.players", "Only players can inspect blocks"));
    };
    let source = source.clone();
    let world = source.world;
    let queued = global.run_in_world(world, move |w| {
        let level = w.level_mut();
        let id = level.entities.players.iter().map(|(id, _)| id).find(|id| {
            level
                .entities
                .store
                .get(*id)
                .is_some_and(|e| e.uuid() == uuid)
        });
        let player = id.and_then(|id| level.entities.players.iter_mut().find(|(p, _)| *p == id));
        let Some((_, player)) = player else {
            source.send_failure(
                &source.global,
                t(
                    "blocklog.inspect.elsewhere",
                    "Inspect from the world you are in",
                    vec![],
                ),
            );
            return;
        };
        let on = !player.connection.inspector.on;
        player.connection.inspector.on = on;
        let line = if on {
            style::success(t(
                "blocklog.inspect.on",
                "Inspector on: hit or use a block to see its history",
                vec![],
            ))
        } else {
            style::text(t("blocklog.inspect.off", "Inspector off", vec![]))
        };
        source.send_system(&source.global, line);
    });
    if !queued {
        return Err(not_running());
    }
    Ok(1)
}

/// A parsed set of filters.
struct Query {
    filter: Filter,
    world: WorldId,
    /// `filter` without who, what and which blocks: what a rollback must see.
    broad: Filter,
}

/// Seconds of a duration like `2h`, `30m`, `1d12h`.
fn parse_duration(text: &str) -> Option<i64> {
    let mut total: i64 = 0;
    let mut number = String::new();
    for c in text.chars() {
        if c.is_ascii_digit() || c == '.' {
            number.push(c);
            continue;
        }
        let unit = match c.to_ascii_lowercase() {
            's' => 1.0,
            'm' => 60.0,
            'h' => 3600.0,
            'd' => 86_400.0,
            'w' => 604_800.0,
            _ => return None,
        };
        let n: f64 = number.parse().ok()?;
        number.clear();
        total = total.checked_add(seconds(n * unit)?)?;
    }
    if !number.is_empty() {
        return None;
    }
    (total > 0).then_some(total)
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "checked to be finite and within ten thousand years first"
)]
fn seconds(s: f64) -> Option<i64> {
    (s.is_finite() && (0.0..3.2e11).contains(&s)).then_some(s as i64)
}

fn bad_filter(text: &str) -> CommandError {
    CommandError::new(
        "%s",
        vec![soulshale_command::Arg::Component(Box::new(t(
            "blocklog.filter",
            "Unknown filter %s: use user:, exclude:, time:, radius:, action:, block:, world:",
            vec![plain(text)],
        )))],
    )
}

fn actors(list: &str, global: &Global) -> Vec<ActorMatch> {
    list.split(',')
        .filter(|n| !n.is_empty())
        .map(|n| {
            let uuid = if n.starts_with('#') {
                None
            } else {
                global.access.find_name(n).map(|(u, _)| u)
            };
            ActorMatch {
                uuid,
                name: n.to_owned(),
            }
        })
        .collect()
}

/// Parses the filters of a lookup, rollback or restore.
fn parse(
    text: &str,
    source: &CommandSource,
    global: &Global,
    rollback: bool,
) -> Result<Query, CommandError> {
    let mut filter = Filter::default();
    let mut world = source.world;
    let mut radius: Option<Option<i32>> = None;
    for word in text.split_whitespace() {
        let (key, rest) = word.split_once(':').ok_or_else(|| bad_filter(word))?;
        match key.to_ascii_lowercase().as_str() {
            "user" | "u" => filter.actors.extend(actors(rest, global)),
            "exclude" | "e" => filter.excluded.extend(actors(rest, global)),
            "time" | "t" => {
                let secs = parse_duration(rest).ok_or_else(|| bad_filter(word))?;
                filter.since_ms = Some(now_ms().saturating_sub(secs.saturating_mul(1000)));
            }
            "radius" | "r" if rest.eq_ignore_ascii_case("global") => radius = Some(None),
            "radius" | "r" => {
                let r: i32 = rest.parse().map_err(|_| bad_filter(word))?;
                radius = Some(Some(r.clamp(0, 30_000_000)));
            }
            "action" | "a" => {
                for a in rest.split(',') {
                    filter.actions |= Action::parse(a).ok_or_else(|| bad_filter(word))?.bit();
                }
            }
            "block" | "b" => filter.blocks.extend(rest.split(',').map(|b| {
                if b.contains(':') {
                    b.to_owned()
                } else {
                    format!("minecraft:{b}")
                }
            })),
            "world" | "w" => {
                let key = if rest.contains(':') {
                    rest.to_owned()
                } else {
                    format!("minecraft:{rest}")
                };
                world = global
                    .dimensions
                    .world(&key)
                    .ok_or_else(|| bad_filter(word))?;
            }
            _ => return Err(bad_filter(word)),
        }
    }
    if rollback && filter.since_ms.is_none() {
        return Err(err("blocklog.needtime", "Give a time, like time:2h"));
    }
    // Without a radius: everywhere when a user is named or from the console, else around the
    // sender for a rollback.
    let radius = radius.unwrap_or_else(|| {
        (rollback && filter.actors.is_empty() && is_player(source)).then_some(DEFAULT_RADIUS)
    });
    if let Some(r) = radius {
        let (x, y, z) = (
            source.pos.x.floor(),
            source.pos.y.floor(),
            source.pos.z.floor(),
        );
        let c = [x, y, z].map(f64_to_i32);
        filter.area = Some((
            c.map(|v| v.saturating_sub(r)),
            c.map(|v| v.saturating_add(r)),
        ));
    }
    let broad = Filter {
        since_ms: filter.since_ms,
        area: filter.area,
        ..Filter::default()
    };
    Ok(Query {
        filter,
        world,
        broad,
    })
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "clamped to the range of i32 first"
)]
fn f64_to_i32(v: f64) -> i32 {
    v.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

fn worlds_of(
    log: &BlockLog,
    world: WorldId,
) -> Result<Vec<(WorldId, std::path::PathBuf)>, CommandError> {
    log.dir_of(world)
        .map(|dir| vec![(world, dir)])
        .ok_or_else(|| err("blocklog.none", "Nothing was recorded in that world"))
}

/// `soulshale blocklog lookup <filters>`.
fn lookup(
    log: &BlockLog,
    source: &CommandSource,
    global: &Global,
    text: &str,
) -> Result<i32, CommandError> {
    let query = parse(text, source, global, false)?;
    let worlds = worlds_of(log, query.world)?;
    let source = source.clone();
    let title = if text.trim().is_empty() {
        "Block log".to_owned()
    } else {
        format!("Block log: {}", text.trim())
    };
    let sent = log.query(
        worlds,
        query.filter,
        Box::new(move |found| {
            let key = source.uuid().unwrap_or(0);
            for line in store_lookup(&source.global, key, found, title, false) {
                source.send_system(&source.global, line);
            }
        }),
    );
    if !sent {
        return Err(log_gone());
    }
    Ok(1)
}

/// The block log's thread ended (an error); nothing can be looked up.
fn log_gone() -> CommandError {
    err(
        "blocklog.gone",
        "The block log is not running; see the server log",
    )
}

/// Keeps a lookup's entries (newest first) for its pages; the lines of the first page.
fn store_lookup(
    global: &Global,
    key: u128,
    mut found: blocklog::Found,
    title: String,
    inspector: bool,
) -> Vec<Component> {
    let Some(log) = global.operator.blocklog.get() else {
        return Vec::new();
    };
    let cut = found.len() >= blocklog::MAX_RESULTS;
    found.sort_by_key(|(_, e)| std::cmp::Reverse(e.time_ms));
    let mut sessions = lock(&log.sessions);
    let session = sessions.entry(key).or_default();
    session.lookup = found;
    session.title = title;
    session.cut = cut;
    session.inspector = inspector;
    page_lines(global, session, 1)
}

/// The lines of page `page` of a session's lookup.
fn page_lines(global: &Global, session: &Session, page: usize) -> Vec<Component> {
    let (shown, page, pages) = style::page(&session.lookup, page, PER_PAGE);
    let mut lines = vec![style::header_page(
        Component::text(session.title.clone()),
        page,
        pages,
    )];
    if session.lookup.is_empty() {
        lines.push(style::text(t(
            "blocklog.empty",
            "No changes recorded",
            vec![],
        )));
        return lines;
    }
    let now = now_ms();
    lines.extend(
        shown
            .iter()
            .map(|(w, e)| entry_line(global, *w, e, now, !session.inspector)),
    );
    if session.cut {
        lines.push(style::warning(t(
            "blocklog.cut",
            "Only the first %s matches are shown; narrow the filters",
            vec![count(blocklog::MAX_RESULTS as u64)],
        )));
    }
    if let Some(pager) = style::pager(PAGE_COMMAND, page, pages) {
        lines.push(pager);
    }
    lines
}

/// `1.5h` ago.
fn ago(now: i64, then: i64) -> String {
    let secs = (now - then).max(0) / 1000;
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m", secs / 60),
        3600..86_400 => format!("{}.{}h", secs / 3600, secs % 3600 / 360),
        _ => format!("{}.{}d", secs / 86_400, secs % 86_400 / 8640),
    }
}

fn short_id(text: &str) -> &str {
    let id = block_id(text);
    id.strip_prefix("minecraft:").unwrap_or(id)
}

/// One entry: `1.5h ago - Alice broke stone (12 64 -3)`, details on hover.
fn entry_line(global: &Global, world: WorldId, e: &Entry, now: i64, with_pos: bool) -> Component {
    let (key, fallback, what) = match e.action {
        Action::Break => ("broke", "%s broke %s", short_id(&e.old).to_owned()),
        Action::Place => ("placed", "%s placed %s", short_id(&e.new).to_owned()),
        Action::Change => ("changed", "%s changed %s", short_id(&e.new).to_owned()),
        Action::Sign => ("sign", "%s wrote on %s", short_id(&e.new).to_owned()),
        Action::Container if e.amount > 0 => (
            "put",
            "%s put in %s",
            format!("{} × {}", e.amount, short_id(&e.old)),
        ),
        Action::Container => (
            "took",
            "%s took %s",
            format!("{} × {}", -i64::from(e.amount), short_id(&e.old)),
        ),
    };
    let mut details = format!(
        "{}\n{} {} {}",
        soulshale_base::date::format_date(u64::try_from(e.time_ms / 1000).unwrap_or(0)),
        e.pos[0],
        e.pos[1],
        e.pos[2]
    );
    if e.action != Action::Container && e.old != e.new {
        let _ = write!(details, "\n{} → {}", e.old, e.new);
    }
    let mut line = style::colored(format!("{} ago ", ago(now, e.time_ms)), style::DECOR)
        .append(style::text(t(
            &format!("blocklog.{key}"),
            fallback,
            vec![name(e.actor.label()), value(what)],
        )))
        .hover(soulshale_protocol::text::HoverEvent::ShowText(
            Component::text(details),
        ));
    if with_pos {
        let tp = format!(
            "/execute in {} run tp @s {} {} {}",
            global.dimensions.name_or_overworld(world),
            e.pos[0],
            e.pos[1],
            e.pos[2]
        );
        line = line.append(style::run(
            style::colored(
                format!(" ({} {} {})", e.pos[0], e.pos[1], e.pos[2]),
                style::DECOR,
            ),
            &tp,
            Component::text("Click to teleport"),
        ));
    }
    line
}

/// The history of a block clicked in inspector mode, to the player.
pub(crate) fn inspected(
    global: &Arc<Global>,
    uuid: u128,
    sink: &dyn PacketSink,
    pos: [i32; 3],
    found: blocklog::Found,
) {
    let title = format!("Block {} {} {}", pos[0], pos[1], pos[2]);
    for line in store_lookup(global, uuid, found, title, true) {
        sink.send(&SystemChat {
            content: line,
            overlay: false,
        });
    }
}

/// Inspector mode in a world without a log.
pub(crate) fn send_nothing_recorded(sink: &dyn PacketSink) {
    sink.send(&SystemChat {
        content: style::text(t("blocklog.empty", "No changes recorded", vec![])),
        overlay: false,
    });
}

/// `soulshale rollback|restore <filters>`: plans it and asks for the confirmation.
fn prepare(
    log: &BlockLog,
    source: &CommandSource,
    global: &Global,
    text: &str,
    restore: bool,
) -> Result<i32, CommandError> {
    let query = parse(text, source, global, true)?;
    let worlds = worlds_of(log, query.world)?;
    let source = source.clone();
    let (wanted, world) = (query.filter, query.world);
    let sent = log.query(
        worlds,
        query.broad,
        Box::new(move |found| {
            let Some(log) = source.global.operator.blocklog.get() else {
                source.send_failure(
                    &source.global,
                    t("blocklog.gone", "The block log is not running", vec![]),
                );
                return;
            };
            let planned = plan::plan(found, &wanted, world, restore);
            let line = preview(&source.global, &planned);
            let key = source.uuid().unwrap_or(0);
            if planned.entries > 0 {
                lock(&log.sessions).entry(key).or_default().plan =
                    Some((planned, std::time::Instant::now()));
            }
            source.send_system(&source.global, line);
        }),
    );
    if !sent {
        return Err(log_gone());
    }
    Ok(1)
}

/// `Rollback: 120 changes at 80 blocks in overworld. [Confirm] [Cancel]`.
fn preview(global: &Global, planned: &plan::Plan) -> Component {
    let what = if planned.restore {
        "Restore"
    } else {
        "Rollback"
    };
    if planned.entries == 0 {
        return style::text(t(
            "blocklog.nothing",
            "%s: no matching changes",
            vec![plain(what)],
        ));
    }
    let mut line = style::text(t(
        "blocklog.preview",
        "%s: %s changes at %s blocks and %s containers in %s.",
        vec![
            plain(what),
            count(planned.entries as u64),
            count(planned.blocks.len() as u64),
            count(planned.items.len() as u64),
            name(global.dimensions.name_or_overworld(planned.world)),
        ],
    ));
    if planned.kept > 0 {
        line = line.append(Component::text(" ")).append(style::warning(t(
            "blocklog.kept",
            "%s blocks changed later by others stay.",
            vec![count(planned.kept as u64)],
        )));
    }
    line.append(Component::text(" "))
        .append(style::button(
            Component::text("Confirm"),
            Component::text(format!("{what} now")),
            ClickEvent::RunCommand("/soulshale blocklog confirm".to_owned()),
        ))
        .append(Component::text(" "))
        .append(style::button(
            Component::text("Cancel"),
            Component::text("Forget it"),
            ClickEvent::RunCommand("/soulshale blocklog cancel".to_owned()),
        ))
}

/// `soulshale blocklog confirm`.
fn confirm(log: &BlockLog, source: &CommandSource, global: &Global) -> Result<i32, CommandError> {
    let key = source.uuid().unwrap_or(0);
    let planned = lock(&log.sessions)
        .get_mut(&key)
        .and_then(|s| s.plan.take())
        .filter(|(_, at)| at.elapsed() <= CONFIRM_WITHIN)
        .map(|(p, _)| p)
        .ok_or_else(|| err("blocklog.noplan", "Nothing waits for a confirmation"))?;
    let what = if planned.restore {
        "Restoring"
    } else {
        "Rolling back"
    };
    source.send_system(
        global,
        style::text(t(
            "blocklog.started",
            "%s %s blocks; you are told when it is done",
            vec![plain(what), count(planned.blocks.len() as u64)],
        )),
    );
    plan::start(log, planned, source.clone());
    Ok(1)
}

/// A rollback or restore is done.
pub(crate) fn applied(
    global: &Global,
    source: &CommandSource,
    restore: bool,
    changed: usize,
    took: Duration,
) {
    let what = if restore { "Restore" } else { "Rollback" };
    source.send_system(
        global,
        style::success(t(
            "blocklog.done",
            "%s done: %s blocks and containers changed in %s s",
            vec![
                plain(what),
                count(changed as u64),
                value(format!("{:.1}", took.as_secs_f64())),
            ],
        )),
    );
}

/// The suggestions of the filters (`soulshale.blocklog.filter`): the keys, then their values.
pub(super) fn suggest(global: &Global, builder: &mut SuggestionsBuilder<'_>) {
    let remaining = builder.remaining();
    let last_start = remaining.rfind(' ').map_or(0, |i| i + 1);
    let word = &remaining[last_start..];
    let mut at = builder.offset(builder.start() + last_start);
    let mut options: Vec<String> = Vec::new();
    match word.split_once(':') {
        None => options.extend(
            [
                "user:", "exclude:", "time:", "radius:", "action:", "block:", "world:",
            ]
            .iter()
            .map(|s| (*s).to_owned()),
        ),
        Some((key, _)) => {
            let values: Vec<String> = match key {
                "user" | "u" | "exclude" | "e" => global
                    .players
                    .snapshot()
                    .into_iter()
                    .map(|p| p.name)
                    .chain(
                        ["#creeper", "#tnt", "#fire", "#lava", "#water", "#enderman"]
                            .map(str::to_owned),
                    )
                    .collect(),
                "time" | "t" => ["30m", "1h", "6h", "1d", "7d"].map(str::to_owned).to_vec(),
                "radius" | "r" => ["5", "10", "20", "50", "100", "global"]
                    .map(str::to_owned)
                    .to_vec(),
                "action" | "a" => Action::ALL.iter().map(|a| a.name().to_owned()).collect(),
                "world" | "w" => global
                    .dimensions
                    .names()
                    .map(|n| n.strip_prefix("minecraft:").unwrap_or(n).to_owned())
                    .collect(),
                _ => Vec::new(),
            };
            options.extend(values.into_iter().map(|v| format!("{key}:{v}")));
        }
    }
    at.suggest_matching(options.iter().map(String::as_str));
    builder.add(at);
}
