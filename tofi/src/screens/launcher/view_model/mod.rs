//! What the design system draws for the launcher: its state as plain values.

use libtofi_rs::entry::Entry;
use tofi_rs_gui_ui::molecules::launcher::Frame;

#[cfg(test)]
mod tests;

/// The frame `entry` shows: the input with its cursor, the results from the first one
/// shown, and the selection.
pub(crate) fn frame(entry: &Entry) -> Frame<'_> {
    Frame {
        input: &entry.input,
        cursor_position: entry.cursor_position,
        results: &entry.results,
        first_result: entry.first_result,
        selection: entry.selection,
    }
}
