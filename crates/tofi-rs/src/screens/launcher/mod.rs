//! The launcher: the input, the results it filters, the selection, and what was chosen.
//!
//! The state is here; [`keys`] changes it from the platform's events, [`view_model`]
//! turns it into what the design system draws, and [`view`] draws it.

pub(crate) mod keys;
pub(crate) mod view;
pub(crate) mod view_model;

#[cfg(test)]
pub(crate) mod tests;

use tofi_rs_core::drun::DesktopEntry;
use tofi_rs_core::entry::Entry;
use tofi_rs_core::matching::{self, MatchingAlgorithm};

/// How the launcher behaves, resolved from the settings.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Options {
    /// drun mode: a result is a desktop entry to launch, and typed text alone is never
    /// chosen.
    pub(crate) drun: bool,
    /// Enter with no matching result does nothing, instead of choosing the typed text.
    pub(crate) require_match: bool,
    /// How the query matches the entries.
    pub(crate) algorithm: MatchingAlgorithm,
    /// Submit as soon as a key leaves exactly one result. Off: upstream's default.
    pub(crate) auto_accept_single: bool,
    /// Whether the cursor is shown; Left and Right then move it before they select.
    pub(crate) show_cursor: bool,
}

/// What the user chose.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Choice {
    /// The typed text, matching nothing (printed; not remembered).
    Input(String),
    /// A result (printed and remembered in the history).
    Result(String),
    /// A desktop entry, named `name` (launched and remembered).
    App {
        /// The result's text, as the history knows it.
        name: String,
        /// What to launch.
        entry: DesktopEntry,
    },
}

/// The launcher's state, and what the loop must do next.
#[derive(Debug)]
pub(crate) struct LauncherScreen {
    /// The input, the results shown, and the selection.
    pub(crate) entry: Entry,
    /// Every entry, unfiltered, in history order.
    all: Vec<String>,
    /// drun entries' keywords, in the order of `all`; empty otherwise.
    keywords: Vec<String>,
    /// The query `entry.results` was last filtered for.
    filtered_for: String,
    /// Desktop entries loaded in drun mode, in the order of `all`.
    drun_entries: Vec<DesktopEntry>,
    /// The entry changed: draw it again.
    pub(crate) redraw: bool,
    /// Enter was pressed: choose the selection.
    pub(crate) submit: bool,
    /// Escape (or Ctrl+C, …) was pressed: cancel.
    pub(crate) close: bool,
    options: Options,
}

impl LauncherScreen {
    /// The launcher over `all` (in drun mode, the names of `drun_entries`), nothing typed.
    pub(crate) fn new(all: Vec<String>, drun_entries: Vec<DesktopEntry>, options: Options) -> Self {
        let keywords = drun_entries.iter().map(|e| e.keywords.clone()).collect();
        Self {
            entry: Entry {
                results: all.clone(),
                show_cursor: options.show_cursor,
                ..Entry::default()
            },
            all,
            keywords,
            filtered_for: String::new(),
            drun_entries,
            redraw: false,
            submit: false,
            close: false,
            options,
        }
    }

    /// Filters the entries again if the query changed since the last time. Navigation
    /// redraws too; only a changed query needs a new list.
    pub(crate) fn refilter(&mut self) {
        if self.entry.input != self.filtered_for {
            self.entry.results = matching::filter(
                &self.all,
                &self.keywords,
                &self.entry.input,
                self.options.algorithm,
            );
            self.filtered_for.clone_from(&self.entry.input);
            tracing::debug!(count = self.entry.results.len(), "results filtered");
        }
    }

    /// What Enter chose, if anything: `None` when there is nothing to choose (no match in
    /// drun mode, or with `require_match`), and the launcher stays open.
    pub(crate) fn take_choice(&mut self) -> Option<Choice> {
        self.submit = false;
        let entry = &self.entry;
        if entry.results.is_empty() {
            if self.options.drun || self.options.require_match {
                return None;
            }
            return Some(Choice::Input(entry.input.clone()));
        }

        let abs_idx = (entry.first_result + entry.selection).min(entry.results.len() - 1);
        let result = entry.results[abs_idx].clone();

        if !self.options.drun {
            return Some(Choice::Result(result));
        }
        match self.drun_entries.iter().find(|e| e.name == result) {
            Some(app) => Some(Choice::App {
                entry: app.clone(),
                name: result,
            }),
            None => {
                tracing::error!("Couldn't find application '{result}' in drun_entries");
                None
            }
        }
    }

    /// Submit as soon as a key leaves exactly one result.
    pub(crate) fn auto_accept_single(&self) -> bool {
        self.options.auto_accept_single
    }
}
