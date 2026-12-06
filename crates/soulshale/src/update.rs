//! An update waiting as `<program>.new` (placed by hand or by `updates.auto-update`) replaces
//! the program at the start and at a restart. The program keeps its name and path, so the
//! scripts and services that start it need no change: the program becomes `<program>.old`
//! (the copy to go back to), `<program>.new` takes its name, and the process goes on with it
//! with the same arguments. If it does not run, the old program runs and the console says
//! why.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use soulshale_net::handover;

/// What the update at the start did, for the process that logs (dispatches and the update's
/// own start carry it over): `<info|error>\t<message>`.
const NOTE: &str = "SOULSHALE_UPDATE_NOTE";

/// The builds of a release archive that are updated together.
const BUILDS: [&str; 3] = ["soulshale", "soulshale-gnu", "soulshale-x86-64-v3"];

/// How the start goes on.
#[derive(Debug)]
pub enum Start {
    /// Start this program.
    Run,
    /// The updated program ran in a child process (Windows) and ended with this code.
    Exit(ExitCode),
}

/// The programs moved by [`swap`]: each one's path, `.new` and `.old`.
#[derive(Debug, Default)]
pub struct Swap {
    moved: Vec<(PathBuf, PathBuf, PathBuf)>,
}

impl Swap {
    /// Puts the previous programs back and the updates back to `.new`.
    pub fn undo(self) {
        for (program, new, old) in self.moved.into_iter().rev() {
            let _ = std::fs::rename(&program, &new);
            let _ = std::fs::rename(&old, &program);
        }
    }
}

/// Moves `<program>.new` over `program`, and the `.new` of the other builds next to it over
/// them, keeping each previous one as `.old`; with the permissions and owner of the previous
/// one. All or nothing.
pub fn swap(program: &Path) -> Result<Swap, String> {
    let mut programs = vec![program.to_path_buf()];
    if let Some(dir) = program.parent() {
        programs.extend(
            BUILDS
                .iter()
                .map(|name| dir.join(name))
                .filter(|p| p != program && p.is_file() && handover::new_program(p).is_file()),
        );
    }
    let mut swap = Swap::default();
    for program in programs {
        let (new, old) = (
            handover::new_program(&program),
            handover::old_program(&program),
        );
        handover::keep_access(&program, &new);
        if let Err(e) = std::fs::rename(&program, &old) {
            swap.undo();
            return Err(format!(
                "cannot move {} to {}: {e}",
                program.display(),
                old.display()
            ));
        }
        if let Err(e) = std::fs::rename(&new, &program) {
            let _ = std::fs::rename(&old, &program);
            swap.undo();
            return Err(format!(
                "cannot move {} to {}: {e}",
                new.display(),
                program.display()
            ));
        }
        swap.moved.push((program, new, old));
    }
    Ok(swap)
}

/// At the start: swaps a waiting `<program>.new` in and goes on with it. Runs first in `run`,
/// while the process has one thread; not in a process that continues another one (handover,
/// waking up, plugin runtime dispatch) or right after an update.
pub fn on_start() -> Start {
    let continued = [
        handover::ENV,
        crate::runtime::DISPATCHED,
        NOTE,
        #[cfg(unix)]
        crate::sleep::WAKE,
    ];
    if continued
        .iter()
        .any(|name| std::env::var_os(name).is_some())
    {
        return Start::Run;
    }
    let Some(program) = handover::program() else {
        return Start::Run;
    };
    let new = handover::new_program(&program);
    if !new.is_file() {
        return Start::Run;
    }
    let checked = match handover::check(&new) {
        Ok(checked) => checked,
        Err(e) => {
            note(
                "error",
                &format!("Update not used: {e}; starting the current program"),
            );
            return Start::Run;
        }
    };
    let swap = match swap(&program) {
        Ok(swap) => swap,
        Err(e) => {
            note(
                "error",
                &format!("Update not used: {e}; starting the current program"),
            );
            return Start::Run;
        }
    };
    note(
        "info",
        &format!(
            "Updated {} from Soulshale {} to {}; the previous program is kept as {}",
            program.display(),
            env!("CARGO_PKG_VERSION"),
            checked.version,
            handover::old_program(&program).display()
        ),
    );
    match start(&program) {
        Ok(code) => Start::Exit(code),
        Err(e) => {
            swap.undo();
            note(
                "error",
                &format!(
                    "Cannot start the updated program {}: {e}. The previous version runs; the \
                     update stays as {}",
                    program.display(),
                    new.display()
                ),
            );
            Start::Run
        }
    }
}

/// What the update at the start did, to log once the logger runs. Runs while the process
/// has one thread.
pub fn take_note() -> Option<String> {
    let text = std::env::var_os(NOTE)?;
    // SAFETY: the process has one thread yet (the logger starts after this).
    unsafe { std::env::remove_var(NOTE) };
    Some(text.to_string_lossy().into_owned())
}

/// Logs a note of [`take_note`].
pub fn log_note(note: Option<String>) {
    let Some(text) = note else {
        return;
    };
    match text.split_once('\t') {
        Some(("error", message)) => log::error!("{message}"),
        Some((_, message)) => log::info!("{message}"),
        None => log::info!("{text}"),
    }
}

fn note(level: &str, message: &str) {
    // SAFETY: `on_start` runs while the process has one thread.
    unsafe { std::env::set_var(NOTE, format!("{level}\t{message}")) };
}

/// Goes on with the updated `program`, same arguments: replaces this process (Unix); returns
/// only if that failed.
#[cfg(unix)]
fn start(program: &Path) -> Result<ExitCode, String> {
    use std::os::unix::process::CommandExt as _;
    let err = std::process::Command::new(program)
        .args(std::env::args_os().skip(1))
        .exec();
    Err(err.to_string())
}

/// Goes on with the updated `program`, same arguments: Windows cannot replace a process, so it
/// runs as a child with this console, and this process waits and exits with its code. Ctrl-C
/// reaches both; only the child stops on it.
#[cfg(not(unix))]
fn start(program: &Path) -> Result<ExitCode, String> {
    let _ = ctrlc::set_handler(|| {});
    let status = std::process::Command::new(program)
        .args(std::env::args_os().skip(1))
        .status()
        .map_err(|e| e.to_string())?;
    Ok(status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from))
}
