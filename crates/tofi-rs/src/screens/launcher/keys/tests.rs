use tofi_rs_core::input::{KEY_BACKSPACE, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_V};

use tofi_rs_core::matching::MatchingAlgorithm;

use super::*;
use crate::screens::launcher::Options;

fn key(key: u32) -> Event {
    Event::Key {
        ctrl: false,
        alt: false,
        shift: false,
        key,
        ch: 0,
    }
}

fn ctrl(key: u32) -> Event {
    Event::Key {
        ctrl: true,
        alt: false,
        shift: false,
        key,
        ch: 0,
    }
}

fn typed(c: char) -> Event {
    Event::Key {
        ctrl: false,
        alt: false,
        shift: false,
        key: u32::MAX,
        ch: c as u32,
    }
}

fn options(auto_accept_single: bool) -> Options {
    Options {
        drun: false,
        require_match: true,
        algorithm: MatchingAlgorithm::Normal,
        auto_accept_single,
        show_cursor: true,
    }
}

fn screen_with(results: &[&str], auto_accept_single: bool) -> LauncherScreen {
    let all = results.iter().map(|&r| r.to_owned()).collect();
    let mut screen = LauncherScreen::new(all, Vec::new(), options(auto_accept_single));
    screen.entry.num_results_drawn = results.len();
    screen
}

fn with_results(results: &[&str]) -> LauncherScreen {
    screen_with(results, false)
}

fn entry(screen: &LauncherScreen) -> &Entry {
    &screen.entry
}

#[test]
fn typing_edits_the_input_and_asks_for_a_redraw() {
    let mut launch = with_results(&["a", "b"]);
    launch.apply(&typed('h'));
    launch.apply(&typed('é'));
    assert_eq!(entry(&launch).input, "hé");
    assert_eq!(entry(&launch).cursor_position, 2);
    assert!(launch.redraw);
    launch.apply(&key(KEY_BACKSPACE));
    assert_eq!(entry(&launch).input, "h");
}

#[test]
fn escape_closes_and_enter_submits_without_a_redraw() {
    let mut launch = with_results(&["a"]);
    launch.apply(&key(KEY_ESC));
    assert!(launch.close);
    let mut launch = with_results(&["a"]);
    launch.apply(&key(KEY_ENTER));
    assert!(launch.submit);
    assert!(!launch.redraw);
}

#[test]
fn an_unbound_key_does_nothing() {
    let mut launch = with_results(&["a"]);
    assert_eq!(launch.apply(&key(u32::MAX)), Effect::None);
    assert!(!launch.redraw && !launch.submit && !launch.close);
}

#[test]
fn left_moves_the_cursor_until_the_start_then_selects() {
    let mut launch = with_results(&["a", "b", "c"]);
    launch.apply(&typed('x'));
    launch.apply(&key(KEY_DOWN));
    assert_eq!(entry(&launch).selection, 1);
    // With a result selected, Left selects the previous one.
    launch.apply(&key(KEY_LEFT));
    assert_eq!(entry(&launch).selection, 0);
    assert_eq!(entry(&launch).cursor_position, 1);
    // At the first result, it moves the cursor.
    launch.apply(&key(KEY_LEFT));
    assert_eq!(entry(&launch).cursor_position, 0);
}

#[test]
fn without_a_shown_cursor_left_only_selects() {
    let mut launch = with_results(&["a", "b"]);
    launch.entry.show_cursor = false;
    launch.apply(&typed('x'));
    launch.apply(&key(KEY_LEFT));
    assert_eq!(entry(&launch).cursor_position, 1);
}

#[test]
fn ctrl_v_asks_for_the_clipboard_and_its_text_is_inserted() {
    let mut launch = with_results(&["a", "b"]);
    assert_eq!(launch.apply(&ctrl(KEY_V)), Effect::Paste);
    launch.apply(&key(KEY_DOWN));
    launch.redraw = false;
    launch.apply(&Event::Paste("pé".to_owned()));
    assert_eq!(entry(&launch).input, "pé");
    assert_eq!(entry(&launch).selection, 0, "a paste resets the selection");
    assert!(launch.redraw);
    launch.redraw = false;
    launch.apply(&Event::PasteEnd);
    assert!(launch.redraw);
}

#[test]
fn auto_accept_submits_when_one_result_is_left() {
    let mut launch = screen_with(&["only"], true);
    launch.apply(&typed('o'));
    assert!(launch.submit);
    let mut launch = screen_with(&["one", "two"], true);
    launch.apply(&typed('o'));
    assert!(!launch.submit);
}
