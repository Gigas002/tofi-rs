//! Carrying out the choice: print it, or launch the desktop entry, and remember it in
//! the history.

use crate::screens::launcher::Choice;
use crate::settings::{LaunchMode, Settings};

#[cfg(test)]
mod tests;

/// Prints or launches `choice`, and adds a chosen result to `mode`'s history.
pub(crate) fn carry_out(choice: Choice, settings: &Settings, mode: LaunchMode) {
    let result = match choice {
        Choice::Input(input) => {
            println!("{input}");
            return;
        }
        Choice::Result(result) => {
            println!("{result}");
            result
        }
        Choice::App { name, entry } => {
            launch(&entry, settings.default_terminal.as_deref());
            name
        }
    };

    #[cfg(feature = "history")]
    if settings.use_history
        && let Some(hp) = super::entries::history_path(mode, settings.history_file.as_deref())
    {
        let mut hist = crate::history::load(&hp).unwrap_or_default();
        hist.add(&result);
        if let Err(e) = crate::history::save(&hist, &hp) {
            tracing::warn!("Failed to save history: {e}");
        }
    }
    #[cfg(not(feature = "history"))]
    let _ = (result, mode);
}

fn launch(entry: &tofi_rs_core::drun::DesktopEntry, terminal: Option<&str>) {
    let argv = launch_argv(entry, terminal);
    let Some((program, args)) = argv.split_first() else {
        tracing::error!("Empty exec command for '{}'", entry.name);
        return;
    };
    match std::process::Command::new(program).args(args).spawn() {
        Ok(_) => tracing::debug!("Launched '{}': {argv:?}", entry.name),
        Err(e) => tracing::error!("Failed to launch '{}': {e}", entry.name),
    }
}

/// Build the argument vector for `entry`, prefixing the terminal command
/// (default `xterm`) when the entry has `Terminal=true`.
pub(crate) fn launch_argv(
    entry: &tofi_rs_core::drun::DesktopEntry,
    terminal: Option<&str>,
) -> Vec<String> {
    let mut argv = tofi_rs_core::drun::exec_args(entry);
    if entry.terminal {
        let term = terminal.filter(|t| !t.is_empty()).unwrap_or("xterm");
        let mut term_argv = tofi_rs_core::drun::split_args(term);
        term_argv.append(&mut argv);
        argv = term_argv;
    }
    argv
}
