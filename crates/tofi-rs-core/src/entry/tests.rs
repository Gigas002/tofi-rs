//! Unit tests for `tofi_rs_core::entry`: selection and scrolling.

use super::Entry;

/// An entry with no input and no results; each test sets what it needs.
fn blank() -> Entry {
    Entry::default()
}

// ── Scrolling / selection navigation ─────────────────────────────────────

/// `reset_selection` zeroes `selection` and `first_result`.
#[test]
fn reset_selection_clears_state() {
    let mut entry = blank();

    entry.results = vec!["a".into(), "b".into(), "c".into()];
    entry.selection = 2;
    entry.first_result = 1;
    entry.reset_selection();

    assert_eq!(entry.selection, 0);
    assert_eq!(entry.first_result, 0);
}

/// After paging wraps past the end, `first_result` can be smaller than
/// the last page size; going back must not underflow.
#[test]
fn select_prev_after_a_wrap_does_not_underflow() {
    let mut entry = blank();

    // 10 results, 4 per page: 8 + 4 wraps to first_result = 2. Then
    // (horizontal mode, long names) only 1 fits.
    entry.results = (0..10).map(|i| i.to_string()).collect();
    entry.first_result = 8;
    entry.num_results_drawn = 4;
    entry.selection = 3;
    entry.select_next();
    assert_eq!(entry.first_result, 2);
    entry.num_results_drawn = 1;

    entry.select_prev();
    // The result before #2 is #1.
    assert_eq!(entry.first_result + entry.selection, 1);
    assert!(entry.first_result <= 2);
}

/// `select_next` increments selection within the visible page.
#[test]
fn select_next_increments_within_page() {
    let mut entry = blank();

    entry.results = vec!["a".into(), "b".into(), "c".into()];
    entry.num_results_drawn = 3;
    entry.selection = 0;
    entry.first_result = 0;

    entry.select_next();
    assert_eq!(entry.selection, 1);
    assert_eq!(entry.first_result, 0);

    entry.select_next();
    assert_eq!(entry.selection, 2);
    assert_eq!(entry.first_result, 0);
}

/// `select_next` wraps `first_result` forward when reaching page end.
#[test]
fn select_next_scrolls_forward() {
    let mut entry = blank();

    // 5 results, page size = 2.
    entry.results = (0..5).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 2;
    entry.selection = 0;
    entry.first_result = 0;

    // Move past the page boundary.
    entry.select_next(); // selection = 1
    entry.select_next(); // selection wraps → 0, first_result += 2 → 2

    assert_eq!(entry.selection, 0);
    assert_eq!(entry.first_result, 2);
}

/// `select_next` wraps `first_result` back to 0 when at the end of all results.
#[test]
fn select_next_wraps_to_beginning() {
    let mut entry = blank();

    // 3 results, page size = 3 → one page; wrapping goes back to 0.
    entry.results = vec!["a".into(), "b".into(), "c".into()];
    entry.num_results_drawn = 3;
    entry.selection = 2;
    entry.first_result = 0;

    entry.select_next(); // selection wraps → 0, first_result = (0+3) % 3 = 0

    assert_eq!(entry.selection, 0);
    assert_eq!(entry.first_result, 0);
}

/// `select_prev` decrements selection within the page.
#[test]
fn select_prev_decrements_within_page() {
    let mut entry = blank();

    entry.results = vec!["a".into(), "b".into(), "c".into()];
    entry.num_results_drawn = 3;
    entry.selection = 2;
    entry.first_result = 0;

    entry.select_prev();
    assert_eq!(entry.selection, 1);
    assert_eq!(entry.first_result, 0);
}

/// `select_prev` scrolls `first_result` back when at the top of the page and
/// there are previous results to show.
#[test]
fn select_prev_scrolls_backward() {
    let mut entry = blank();

    // 5 results, page size = 2; we are on the second page.
    entry.results = (0..5).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 2;
    entry.last_num_results_drawn = 2;
    entry.selection = 0;
    entry.first_result = 2; // showing results [2, 3]

    entry.select_prev(); // first_result goes back; selection = last-1

    // first_result (2) == nsel (2), not > nsel, so falls into the `> 0` branch.
    assert_eq!(entry.first_result, 0);
    assert_eq!(entry.selection, 1); // first_result was 2, so selection = 2 - 1 = 1
}

/// `select_prev` at the very first result (selection=0, first_result=0) is a
/// no-op — the caller stays at position 0.
#[test]
fn select_prev_noop_at_start() {
    let mut entry = blank();

    entry.results = vec!["a".into(), "b".into()];
    entry.num_results_drawn = 2;
    entry.selection = 0;
    entry.first_result = 0;

    entry.select_prev();

    assert_eq!(entry.selection, 0);
    assert_eq!(entry.first_result, 0);
}

/// `select_next_page` advances `first_result` by `num_results_drawn`.
#[test]
fn select_next_page_advances_window() {
    let mut entry = blank();

    entry.results = (0..10).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 3;
    entry.selection = 1;
    entry.first_result = 0;

    entry.select_next_page();

    assert_eq!(entry.selection, 0);
    assert_eq!(entry.first_result, 3);
    assert_eq!(entry.last_num_results_drawn, 3);
}

/// `select_next_page` wraps back to 0 when past the end.
#[test]
fn select_next_page_wraps() {
    let mut entry = blank();

    entry.results = (0..4).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 3;
    entry.selection = 0;
    entry.first_result = 2; // 2 + 3 = 5 ≥ 4 → wraps to 0

    entry.select_next_page();

    assert_eq!(entry.first_result, 0);
    assert_eq!(entry.selection, 0);
}

/// `select_prev_page` moves `first_result` back by `last_num_results_drawn`.
#[test]
fn select_prev_page_moves_back() {
    let mut entry = blank();

    entry.results = (0..10).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 3;
    entry.last_num_results_drawn = 3;
    entry.selection = 2;
    entry.first_result = 6;

    entry.select_prev_page();

    assert_eq!(entry.first_result, 3);
    assert_eq!(entry.selection, 0);
}

/// `select_prev_page` clamps to 0 when `first_result` < `last_num_results_drawn`.
#[test]
fn select_prev_page_clamps_to_zero() {
    let mut entry = blank();

    entry.results = (0..10).map(|i| i.to_string()).collect();
    entry.num_results_drawn = 3;
    entry.last_num_results_drawn = 5;
    entry.first_result = 2; // 2 < 5 → clamps to 0

    entry.select_prev_page();

    assert_eq!(entry.first_result, 0);
    assert_eq!(entry.selection, 0);
}

// ── Additional rendering paths ────────────────────────────────────────────
