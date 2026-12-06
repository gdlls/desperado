//! Proxy-wide vanish of the proxy's admins (`admins`): the proxy keeps who is vanished
//! (`vanished.txt` next to `proxy.toml`, so it survives restarts and `proxy upgrade`), tells
//! every Soulshale server the admin connects to before it joins (the signed standing of the
//! login), and keeps vanished admins out of everything the proxy shows: the server list, `glist`,
//! `/server`, the `BungeeCord` player lists, query and the `/world` suggestions.
//!
//! `/soulshale vanish` on a server reaches the proxy over
//! [`soulshale_net::PROXY_VANISH_CHANNEL`]; the console's `vanish <player> [on|off]` works
//! while the admin is offline too.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use soulshale_protocol::types::Uuid;

use crate::{Control, Shared};

/// The file of the vanished admins: one line per admin, its UUID (`-` if unknown) and its
/// lower-case name.
const FILE: &str = "vanished.txt";

/// A vanished admin: UUID if known, lower-case name.
type Entry = (Option<Uuid>, String);

/// The vanished admins.
#[derive(Debug, Default)]
pub(crate) struct Vanished {
    file: Option<PathBuf>,
    entries: Mutex<Vec<Entry>>,
}

fn matches(entry: &Entry, id: Option<Uuid>, name: &str) -> bool {
    (entry.0.is_some() && entry.0 == id) || entry.1 == name
}

impl Vanished {
    /// Loads the file of the proxy's folder `dir` (none = kept in memory only).
    pub(crate) fn open(dir: Option<&Path>) -> Self {
        let file = dir.map(|d| d.join(FILE));
        let entries = file
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .map(|text| {
                text.lines()
                    .filter_map(|l| l.split_once(' '))
                    .map(|(id, name)| (Uuid::parse(id), name.trim().to_ascii_lowercase()))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            file,
            entries: Mutex::new(entries),
        }
    }

    /// Whether the player is vanished; `name` alone finds an admin that is offline.
    pub(crate) fn contains(&self, id: Option<Uuid>, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.iter().any(|e| matches(e, id, &name))
    }

    /// Vanishes a player or shows it again; whether that changed anything.
    pub(crate) fn set(&self, id: Option<Uuid>, name: &str, on: bool) -> bool {
        let name = name.to_ascii_lowercase();
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        let before = entries.len();
        let found = entries.iter_mut().find(|e| matches(e, id, &name));
        let changed = match (found, on) {
            (Some(entry), true) => {
                // Learn the UUID and the current name.
                let fresh = (id.or(entry.0), name);
                let changed = *entry != fresh;
                *entry = fresh;
                changed
            }
            (None, true) => {
                entries.push((id, name));
                true
            }
            (_, false) => {
                entries.retain(|e| !matches(e, id, &name));
                entries.len() != before
            }
        };
        if changed && let Some(file) = &self.file {
            let mut text = String::new();
            for (id, name) in entries.iter() {
                let id = id.map_or_else(|| "-".to_owned(), |i| i.to_string());
                text.push_str(&id);
                text.push(' ');
                text.push_str(name);
                text.push('\n');
            }
            if let Err(e) = std::fs::write(file, text) {
                log::warn!("Cannot write {}: {e}", file.display());
            }
        }
        changed
    }
}

impl Shared {
    /// Whether the player is one of the proxy's admins.
    pub(crate) fn is_admin(&self, id: Uuid, name: &str) -> bool {
        self.config().is_admin(name, &id.to_string())
    }

    /// What the proxy vouches for about the player at a server's login.
    pub(crate) fn standing(&self, id: Uuid, name: &str) -> soulshale_net::velocity::Standing {
        let admin = self.is_admin(id, name);
        soulshale_net::velocity::Standing {
            admin,
            vanished: admin && self.vanished.contains(Some(id), name),
        }
    }

    /// Vanishes the admin `name` (online or not) or shows it again; with `tell`, an online
    /// admin's server is told too. Whether that changed anything.
    pub(crate) fn set_vanished(&self, id: Option<Uuid>, name: &str, on: bool, tell: bool) -> bool {
        let changed = self.vanished.set(id, name, on);
        let control = match self.players.lock() {
            Ok(mut players) => {
                let online = players
                    .iter_mut()
                    .find(|(pid, p)| Some(**pid) == id || p.name.eq_ignore_ascii_case(name));
                let control = online.map(|(_, p)| {
                    p.vanished = on;
                    p.control.clone()
                });
                self.update_status(&players);
                control
            }
            Err(_) => None,
        };
        if tell && let Some(control) = control {
            let _ = control.try_send(Control::Vanish(on));
        }
        changed
    }
}

/// The console's `vanish <player> [on|off]` (also as `soulshale vanish` and `soul vanish`).
pub(crate) fn console(shared: &Shared, args: &[&str]) -> String {
    let (name, wanted) = match args {
        [name] => (*name, None),
        [name, "on"] => (*name, Some(true)),
        [name, "off"] => (*name, Some(false)),
        _ => return "Usage: vanish <player> [on|off]".to_owned(),
    };
    let online = shared.players.lock().ok().and_then(|players| {
        players
            .iter()
            .find(|(_, p)| p.name.eq_ignore_ascii_case(name))
            .map(|(id, p)| (*id, p.name.clone()))
    });
    let id = online
        .as_ref()
        .map(|(id, _)| *id)
        .or_else(|| Uuid::parse(name));
    let shown = online.as_ref().map_or(name, |(_, n)| n.as_str());
    let config = shared.config();
    let id_text = id.map(|i| i.to_string()).unwrap_or_default();
    if !config.is_admin(shown, &id_text) {
        return format!("{shown} is no proxy admin (admins in proxy.toml).");
    }
    let now = shared.vanished.contains(id, shown);
    let on = wanted.unwrap_or(!now);
    shared.set_vanished(id, shown, on, true);
    let state = if on { "vanished" } else { "visible" };
    if online.is_some() {
        format!("{shown} is {state} on every server now.")
    } else {
        format!("{shown} is {state} on every server from their next join.")
    }
}
