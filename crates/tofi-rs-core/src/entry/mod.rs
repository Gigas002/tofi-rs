//! What the launcher shows: the input, the results, and which one is selected.
//!
//! Pure state: drawing it is the design system's job (`tofi-rs-gui-ui`).

#[cfg(test)]
mod tests;

/// Maximum number of Unicode codepoints in the input buffer.
pub const MAX_INPUT_LENGTH: usize = 256;

/// The launcher's state: the input with its cursor, the results, and the selection.
#[derive(Debug, Clone)]
pub struct Entry {
    /// UTF-8 input string.
    pub input: String,
    /// Cursor position in Unicode codepoints.
    pub cursor_position: usize,
    /// Index of the currently selected result (0-based).
    pub selection: usize,
    /// Index of the first visible result (for scrolling).
    pub first_result: usize,
    /// Result strings to display.
    pub results: Vec<String>,
    /// Number of results actually drawn in the last update (set after each draw).
    pub num_results_drawn: usize,
    /// Number of results drawn in the *previous* update — used for page scrolling.
    pub last_num_results_drawn: usize,
    /// Whether the cursor is shown; Left and Right move it only then, and select
    /// otherwise.
    pub show_cursor: bool,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            input: String::new(),
            cursor_position: 0,
            selection: 0,
            first_result: 0,
            results: Vec::new(),
            num_results_drawn: 0,
            last_num_results_drawn: 0,
            show_cursor: true,
        }
    }
}

impl Entry {
    // ── Selection / scrolling ─────────────────────────────────────────────────

    /// Reset selection to the first result and scroll back to the top.
    ///
    /// Should be called when the input changes (results list is rebuilt).
    pub fn reset_selection(&mut self) {
        self.selection = 0;
        self.first_result = 0;
    }

    /// Move the selection one item forward, scrolling the visible window when
    /// the selection reaches the end of the currently drawn results.
    pub fn select_next(&mut self) {
        let nsel = self.num_results_drawn.min(self.results.len()).max(1);

        self.selection += 1;
        if self.selection >= nsel {
            self.selection -= nsel;
            if !self.results.is_empty() {
                self.first_result = (self.first_result + nsel) % self.results.len();
            } else {
                self.first_result = 0;
            }
            self.last_num_results_drawn = self.num_results_drawn;
        }
    }

    /// Move the selection one item backward, scrolling the visible window when
    /// the selection reaches the beginning of the currently drawn results.
    pub fn select_prev(&mut self) {
        if self.selection > 0 {
            self.selection -= 1;
            return;
        }

        let nsel = self.num_results_drawn.min(self.results.len()).max(1);

        if self.first_result > nsel {
            let page = self.last_num_results_drawn;
            if (1..=self.first_result).contains(&page) {
                // Back to the previous page, on its last result.
                self.first_result -= page;
                self.selection = page - 1;
            } else {
                // After wrapping around, the previous page's size is unknown:
                // step back one result.
                self.first_result -= 1;
                self.selection = 0;
            }
        } else if self.first_result > 0 {
            self.selection = self.first_result - 1;
            self.first_result = 0;
        }
    }

    /// Jump forward one page (skip `num_results_drawn` items).
    pub fn select_next_page(&mut self) {
        self.first_result += self.num_results_drawn;
        if self.first_result >= self.results.len() {
            self.first_result = 0;
        }
        self.selection = 0;
        self.last_num_results_drawn = self.num_results_drawn;
    }

    /// Jump backward one page (skip back `last_num_results_drawn` items).
    pub fn select_prev_page(&mut self) {
        if self.first_result >= self.last_num_results_drawn {
            self.first_result -= self.last_num_results_drawn;
        } else {
            self.first_result = 0;
        }
        self.selection = 0;
        self.last_num_results_drawn = self.num_results_drawn;
    }
}
