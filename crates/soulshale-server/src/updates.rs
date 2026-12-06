//! `updates`: tells the console when a newer Soulshale release is out and, with
//! `updates.auto-update`, downloads it as `<program>.new` for the next start. A background
//! thread asks GitHub's release list shortly after the start and then once a day; off, it
//! does not run.

mod download;
mod version;

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use soulshale_config::UpdateRules;

use version::{Minecraft, Release, Version};

/// The release list (newest first; pre-releases included).
const RELEASES: &str = "https://api.github.com/repos/hthoene/soulshale/releases?per_page=30";
/// For testing only (docs/development.md, "Releases"): another release list, which may then
/// also be served (with its files) over plain HTTP.
const TEST_RELEASES: &str = "SOULSHALE_TEST_RELEASES_URL";
/// The release page when the list names none.
const DOWNLOADS: &str = "https://github.com/hthoene/soulshale/releases";
/// The first check after the start: the start is done by then.
const FIRST_CHECK: Duration = Duration::from_secs(30);
/// Between checks.
const INTERVAL: Duration = Duration::from_hours(24);
/// How often a waiting thread looks whether it was turned off.
const POLL: Duration = Duration::from_secs(60);
/// Largest release list read.
const MAX_LIST: u64 = 8 << 20;

/// The running update check, while `updates.check` is on.
#[derive(Debug, Default)]
pub(crate) struct Updates {
    running: Option<Arc<Shared>>,
}

#[derive(Debug)]
struct Shared {
    on: AtomicBool,
    auto_update: AtomicBool,
}

impl Updates {
    /// Starts or stops the check for the current rules.
    pub(crate) fn apply(&mut self, rules: &UpdateRules) {
        match (&self.running, rules.check) {
            (Some(shared), true) => shared
                .auto_update
                .store(rules.auto_update, Ordering::Relaxed),
            (Some(_), false) => self.stop(),
            (None, true) => {
                let shared = Arc::new(Shared {
                    on: AtomicBool::new(true),
                    auto_update: AtomicBool::new(rules.auto_update),
                });
                let thread = Arc::clone(&shared);
                let spawned = std::thread::Builder::new()
                    .name("Update check".to_owned())
                    .spawn(move || run(&thread));
                match spawned {
                    Ok(_) => self.running = Some(shared),
                    Err(e) => log::debug!("Update check not started: {e}"),
                }
            }
            (None, false) => {}
        }
    }

    fn stop(&mut self) {
        if let Some(shared) = self.running.take() {
            shared.on.store(false, Ordering::Relaxed);
        }
    }
}

impl Drop for Updates {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The thread: checks after [`FIRST_CHECK`] and then every [`INTERVAL`] until turned off.
fn run(shared: &Shared) {
    let running = Version::parse(env!("CARGO_PKG_VERSION"));
    let minecraft = Minecraft::parse(soulshale_data::version::VERSION_ID);
    let (Some(running), Some(minecraft)) = (running, minecraft) else {
        log::debug!("Update check: the running version cannot be compared");
        return;
    };
    let mut told = HashSet::new();
    let mut wait = FIRST_CHECK;
    loop {
        let until = Instant::now() + wait;
        loop {
            if !shared.on.load(Ordering::Relaxed) {
                return;
            }
            match until.checked_duration_since(Instant::now()) {
                Some(left) if !left.is_zero() => std::thread::sleep(left.min(POLL)),
                _ => break,
            }
        }
        let auto_update = shared.auto_update.load(Ordering::Relaxed);
        match releases() {
            Ok(releases) => check(&releases, &running, &minecraft, &mut told, auto_update),
            Err(e) => log::debug!("Update check failed: {e}"),
        }
        wait = INTERVAL;
    }
}

/// Tells about each newer release once; downloads one for the same Minecraft version when
/// `auto_update`.
fn check(
    releases: &[Release],
    running: &Version,
    minecraft: &Minecraft,
    told: &mut HashSet<String>,
    auto_update: bool,
) {
    let this = env!("CARGO_PKG_VERSION");
    let (same, other) = version::newer(releases, running, minecraft);
    if let Some(release) = same {
        if told.insert(release.version_text.clone()) {
            log::info!(
                "A new Soulshale version is available: {} (Minecraft {}). You are running \
                 {this}. Download: {}",
                release.version_text,
                release.minecraft_text,
                release.url,
            );
        }
        if auto_update {
            download::update(release);
        }
    }
    if let Some(release) = other
        && told.insert(release.version_text.clone())
    {
        log::info!(
            "A new Soulshale version is available for another Minecraft version: {} \
             (Minecraft {}; this server is for Minecraft {}). You are running {this}. \
             Download: {}",
            release.version_text,
            release.minecraft_text,
            soulshale_data::version::VERSION_ID,
            release.url,
        );
    }
}

/// A client with short timeouts, HTTPS only.
fn agent(read: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_send_request(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(read))
        .https_only(test_releases().is_none())
        .user_agent(concat!("Soulshale/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn test_releases() -> Option<String> {
    std::env::var(TEST_RELEASES)
        .ok()
        .filter(|url| !url.is_empty())
}

/// The published releases (drafts and tags of another form left out).
fn releases() -> Result<Vec<Release>, String> {
    let body = agent(Duration::from_secs(15))
        .get(test_releases().as_deref().unwrap_or(RELEASES))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .into_with_config()
        .limit(MAX_LIST)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    let list: serde_json::Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
    let list = list.as_array().ok_or("the release list is no array")?;
    Ok(list.iter().filter_map(parse_release).collect())
}

fn parse_release(release: &serde_json::Value) -> Option<Release> {
    if release.get("draft").and_then(serde_json::Value::as_bool) == Some(true) {
        return None;
    }
    let text = |value: &serde_json::Value, key| Some(value.get(key)?.as_str()?.to_owned());
    let assets = release
        .get("assets")
        .and_then(serde_json::Value::as_array)
        .map(|assets| {
            assets
                .iter()
                .filter_map(|a| Some((text(a, "name")?, text(a, "browser_download_url")?)))
                .collect()
        })
        .unwrap_or_default();
    Release::from_tag(
        release.get("tag_name")?.as_str()?,
        text(release, "html_url").unwrap_or_else(|| DOWNLOADS.to_owned()),
        assets,
    )
}
