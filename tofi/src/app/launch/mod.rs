//! The launcher's state and how the platform's events change it.
//!
//! The entry (input, cursor, results, selection) lives here, not in the platform: the
//! Wayland connection only reports key presses and pasted text, and [`Launch::apply`]
//! decides what they do.

use libtofi_rs::drun::DesktopEntry;
use libtofi_rs::entry::{Entry, MAX_INPUT_LENGTH};
use libtofi_rs::input::{self, KeyAction};
use tofi_rs_wayland::Event;

#[cfg(test)]
mod tests;

/// What the frontend must do for an event, beyond changing the state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect {
    /// Nothing more.
    None,
    /// Ask the platform for the clipboard's text (Ctrl+V).
    Paste,
}

/// The launcher's state, and what the loop must do next.
#[derive(Debug, Default)]
pub(crate) struct Launch {
    /// The entry; `None` until it is drawn the first time (or ever, without the
    /// `renderer` feature): keys then only close or submit.
    pub(crate) entry: Option<Entry>,
    /// Desktop entries loaded in drun mode, in the order of the results; read only when
    /// submitting, which needs the `renderer` feature.
    #[cfg_attr(not(feature = "renderer"), allow(dead_code))]
    pub(crate) drun_entries: Vec<DesktopEntry>,
    /// The entry changed: draw it again.
    pub(crate) redraw: bool,
    /// Enter was pressed: submit the selection.
    pub(crate) submit: bool,
    /// Escape (or Ctrl+C, …) was pressed: cancel.
    pub(crate) close: bool,
    /// Submit as soon as a key leaves exactly one result. Off: upstream's default.
    pub(crate) auto_accept_single: bool,
}

impl Launch {
    /// Applies `event` to the state and says what else to do.
    pub(crate) fn apply(&mut self, event: &Event) -> Effect {
        match event {
            Event::Key {
                ctrl,
                alt,
                shift,
                key,
                ch,
            } => self.key(*ctrl, *alt, *shift, *key, *ch),
            Event::Paste(text) => {
                // Insert the received text at the cursor.
                if let Some(entry) = self.entry.as_mut() {
                    for c in text.chars() {
                        input::add_char(
                            &mut entry.input,
                            &mut entry.cursor_position,
                            c,
                            MAX_INPUT_LENGTH,
                        );
                    }
                    entry.reset_selection();
                }
                self.redraw = true;
                Effect::None
            }
            Event::PasteEnd => {
                self.redraw = true;
                Effect::None
            }
        }
    }

    /// One key press: classify it into a [`KeyAction`] and apply it.
    ///
    /// `Close` and `Submit` return early without setting `redraw`. `Unknown` (unbound
    /// key) returns early without triggering `auto_accept_single` or `redraw`. All other
    /// actions set `redraw` and, when `auto_accept_single` is enabled and exactly one
    /// result remains, `submit`.
    fn key(&mut self, ctrl: bool, alt: bool, shift: bool, key: u32, ch: u32) -> Effect {
        let action = input::classify_keypress(ctrl, alt, shift, key, ch);
        tracing::debug!("handle_keypress: action={action:?}");

        let mut effect = Effect::None;
        match action {
            // ── Terminal actions (return immediately, no redraw) ───────────────
            KeyAction::Close => {
                tracing::debug!("handle_keypress: Close → setting state.closed = true");
                self.close = true;
                return Effect::None;
            }
            KeyAction::Submit => {
                tracing::debug!("handle_keypress: Submit → setting state.submit = true");
                self.submit = true;
                return Effect::None;
            }
            // ── Unbound key ───────────────────────────────────────────────────
            KeyAction::Unknown => {
                tracing::debug!("handle_keypress: Unknown key — no action");
                return Effect::None;
            }
            // ── Clipboard ─────────────────────────────────────────────────────
            KeyAction::Paste => effect = Effect::Paste,
            // ── Editing and navigation ────────────────────────────────────────
            action => {
                if let Some(entry) = self.entry.as_mut() {
                    edit(entry, action);
                }
            }
        }

        // auto_accept_single fires after any bound key that is not Close, Submit, or Unknown.
        if self.auto_accept_single
            && let Some(entry) = self.entry.as_ref()
            && entry.results.len() == 1
        {
            self.submit = true;
        }

        self.redraw = true;
        effect
    }
}

/// Applies an editing or navigation `action` to `entry`.
fn edit(entry: &mut Entry, action: KeyAction) {
    match action {
        KeyAction::InsertChar(c) => {
            input::add_char(
                &mut entry.input,
                &mut entry.cursor_position,
                c,
                MAX_INPUT_LENGTH,
            );
            entry.reset_selection();
        }
        KeyAction::DeleteChar => {
            input::delete_char(&mut entry.input, &mut entry.cursor_position);
            entry.reset_selection();
        }
        KeyAction::DeleteWord => {
            input::delete_word(&mut entry.input, &mut entry.cursor_position);
            entry.reset_selection();
        }
        KeyAction::ClearInput => {
            input::clear_input(&mut entry.input, &mut entry.cursor_position);
            entry.reset_selection();
        }
        KeyAction::PrevCursorOrResult => {
            if entry.show_cursor && entry.selection == 0 && entry.cursor_position > 0 {
                entry.cursor_position -= 1;
            } else {
                entry.select_prev();
            }
        }
        KeyAction::NextCursorOrResult => {
            let n_chars = entry.input.chars().count();
            if entry.show_cursor && entry.cursor_position < n_chars {
                entry.cursor_position += 1;
            } else {
                entry.select_next();
            }
        }
        KeyAction::PrevResult => entry.select_prev(),
        KeyAction::NextResult => entry.select_next(),
        KeyAction::ResetSelection => entry.reset_selection(),
        KeyAction::PrevPage => entry.select_prev_page(),
        KeyAction::NextPage => entry.select_next_page(),
        KeyAction::Close | KeyAction::Submit | KeyAction::Unknown | KeyAction::Paste => {}
    }
}
