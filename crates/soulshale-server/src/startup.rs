//! The startup profile: how long each step of [`ServerBuilder::start`](crate::ServerBuilder)
//! took, logged at debug level once the server is up (`SOULSHALE_LOG=debug`), and the lines of
//! a start the console marks in the colours of the commands.

use std::time::{Duration, Instant};

use soulshale_protocol::text::style;

/// The steps of one start, each with the time since the step before.
pub(crate) struct StartupPhases {
    last: Instant,
    laps: Vec<(&'static str, Duration)>,
}

impl StartupPhases {
    pub(crate) fn new() -> StartupPhases {
        StartupPhases {
            last: Instant::now(),
            laps: Vec::with_capacity(32),
        }
    }

    /// Ends the step `name`.
    pub(crate) fn lap(&mut self, name: &'static str) {
        let now = Instant::now();
        self.laps.push((name, now - self.last));
        self.last = now;
    }

    /// Logs every step that took at least a millisecond.
    pub(crate) fn log(&self) {
        if !log::log_enabled!(log::Level::Debug) {
            return;
        }
        let mut line = String::from("Startup phases (ms):");
        for (name, took) in &self.laps {
            let ms = took.as_secs_f64() * 1000.0;
            if ms >= 1.0 {
                line.push_str(&format!(" {name} {ms:.0},"));
            }
        }
        line.pop();
        log::debug!("{line}");
    }
}

/// `Starting <version>`, the version marked as a title.
pub(crate) fn log_starting(version: &str) {
    log::info!("Starting {}", style::console(style::TITLE, version));
}

/// `Preparing level "<name>"`, the name marked.
pub(crate) fn log_preparing(level: &str) {
    log::info!("Preparing level \"{}\"", style::console(style::NAME, level));
}

/// Vanilla's `Done (1.234s)! For help, type "help"`, marked as a success. Panels wait for
/// `)! For help, type ` (the Pterodactyl egg): the marks stay outside of it.
pub(crate) fn log_done(started: Instant) {
    let took = started.elapsed().as_secs_f64();
    let done = format_args!("Done ({took:.3}s)! For help, type \"help\"");
    log::info!("{}", style::console(style::SUCCESS, done));
}

/// `Loaded world <name> (<key>)`, the name marked.
pub(crate) fn log_loaded_world(name: &str, key: &str) {
    log::info!("Loaded world {} ({key})", style::console(style::NAME, name));
}
