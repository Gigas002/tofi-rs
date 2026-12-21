//! The entries for the mode: standard input (dmenu), the commands on `$PATH` (run), or
//! the desktop entries (drun), each ordered by the history.

pub(crate) mod commands;

use tofi_rs_core::drun::DesktopEntry;

use crate::settings::{LaunchMode, Settings};

#[cfg(test)]
mod tests;

/// The entries for `mode`, most used first; in drun mode, the names with their desktop
/// entries.
pub(crate) fn load(mode: LaunchMode, settings: &Settings) -> (Vec<String>, Vec<DesktopEntry>) {
    match mode {
        LaunchMode::Dmenu => {
            #[cfg_attr(not(feature = "history"), allow(unused_mut))]
            let mut items = tofi_rs_core::dmenu::read_lines(!settings.ascii_input);
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) = history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                sort_by_history(&mut items, &hist);
            }
            (items, Vec::new())
        }
        LaunchMode::Run => {
            #[cfg_attr(not(feature = "history"), allow(unused_mut))]
            let mut commands = commands::run_commands_cached();
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) = history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                sort_by_history(&mut commands, &hist);
            }
            (commands, Vec::new())
        }
        LaunchMode::Drun => {
            let dirs = tofi_rs_core::drun::application_dirs();
            // Without a cache directory, don't cache: a fixed path in /tmp
            // could be planted by another user, and the cache holds commands.
            #[cfg_attr(not(feature = "history"), allow(unused_mut))]
            let mut entries = match tofi_rs_core::drun::default_cache_path() {
                Some(cache_path) => {
                    tofi_rs_core::drun::entries_cached(&dirs, &cache_path).unwrap_or_default()
                }
                None => tofi_rs_core::drun::scan(&dirs),
            };
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) = history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                sort_drun_by_history(&mut entries, &hist);
            }
            let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
            (names, entries)
        }
    }
}

#[cfg(feature = "history")]
pub(crate) fn history_path(
    mode: LaunchMode,
    history_file: Option<&str>,
) -> Option<std::path::PathBuf> {
    history_file
        .map(std::path::PathBuf::from)
        .or_else(|| match mode {
            LaunchMode::Dmenu => None,
            LaunchMode::Drun => crate::history::default_history_path(true),
            LaunchMode::Run => crate::history::default_history_path(false),
        })
}

#[cfg(feature = "history")]
pub(crate) fn sort_by_history(items: &mut [String], hist: &crate::history::AppHistory) {
    use std::collections::HashMap;
    let scores: HashMap<&str, i32> = hist
        .entries()
        .iter()
        .map(|p| (p.name.as_str(), p.run_count as i32))
        .collect();
    items.sort_by(|a, b| {
        scores
            .get(a.as_str())
            .copied()
            .unwrap_or(0)
            .cmp(&scores.get(b.as_str()).copied().unwrap_or(0))
            .reverse()
    });
}

#[cfg(feature = "history")]
pub(crate) fn sort_drun_by_history(
    entries: &mut [tofi_rs_core::drun::DesktopEntry],
    hist: &crate::history::AppHistory,
) {
    use std::collections::HashMap;
    let scores: HashMap<&str, i32> = hist
        .entries()
        .iter()
        .map(|p| (p.name.as_str(), p.run_count as i32))
        .collect();
    entries.sort_by(|a, b| {
        scores
            .get(a.name.as_str())
            .copied()
            .unwrap_or(0)
            .cmp(&scores.get(b.name.as_str()).copied().unwrap_or(0))
            .reverse()
    });
}
