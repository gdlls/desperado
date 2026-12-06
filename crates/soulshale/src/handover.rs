//! `restart.keep-players`: the stopped server replaces this process with the server program,
//! which takes the players' connections over ([`soulshale_net::handover`]).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use soulshale_net::handover::Package;

/// The program file this process runs, taken at the start: once the file is replaced, the
/// running program no longer has a path.
pub fn program() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// Replaces this process with `program`, after moving `<program>.new` over it if that one
/// runs. Returns only if starting it failed; the players are disconnected then.
pub fn exec(package: Package, program: Option<&Path>) {
    let Some(program) = program else {
        log::error!("Cannot keep the players: the server program's path is unknown");
        return;
    };
    update(program);
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    log::info!(
        "Starting {} with {} players",
        program.display(),
        package.players()
    );
    log::logger().flush();
    let err = package.exec(program, &args);
    log::error!(
        "Cannot start {}: {err}; the players were disconnected",
        program.display()
    );
}

/// Moves `<program>.new` over `program` if it runs (`version`); otherwise the program stays.
fn update(program: &Path) {
    let mut new = program.as_os_str().to_owned();
    new.push(".new");
    let new = PathBuf::from(new);
    if !new.is_file() {
        return;
    }
    match std::process::Command::new(&new).arg("version").output() {
        Ok(output) if output.status.success() => match std::fs::rename(&new, program) {
            Ok(()) => log::info!(
                "Updated {}: {}",
                program.display(),
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                    .unwrap_or_default()
            ),
            Err(e) => log::error!(
                "Cannot move {} over {}: {e}; restarting the current program",
                new.display(),
                program.display()
            ),
        },
        Ok(output) => log::error!(
            "{} does not run ({}); restarting the current program",
            new.display(),
            output.status
        ),
        Err(e) => log::error!(
            "Cannot run {}: {e}; restarting the current program",
            new.display()
        ),
    }
}
