use tofi_rs_core::input::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_V};

use super::*;
use crate::screens::launcher::tests::screen as launcher;
use crate::testing::{FakePainter, ScriptedPlatform, ctrl, key, typed};

#[test]
fn typing_filters_and_draws_each_change_then_enter_chooses() {
    let mut screen = launcher(&["firefox", "foot", "gimp"]);
    let mut platform = ScriptedPlatform::new(vec![
        vec![typed('f')],
        vec![typed('o'), key(KEY_DOWN)],
        vec![key(KEY_ENTER)],
    ]);
    let mut painter = FakePainter::fitting(5);
    let choice = run(&mut screen, &mut platform, &mut painter).unwrap();
    assert_eq!(choice, Some(Choice::Result("firefox".to_owned())));
    // One draw per batch that changed something; Enter draws nothing.
    assert_eq!(painter.frames.len(), 2);
    assert_eq!(platform.presents, 2);
    assert_eq!(painter.frames[0].input, "f");
    assert_eq!(painter.frames[1].results, ["foot", "firefox"]);
    assert_eq!(painter.frames[1].selection, 1);
}

#[test]
fn escape_cancels() {
    let mut screen = launcher(&["a"]);
    let mut platform = ScriptedPlatform::new(vec![vec![key(KEY_ESC)]]);
    let mut painter = FakePainter::fitting(5);
    assert_eq!(run(&mut screen, &mut platform, &mut painter).unwrap(), None);
    assert!(painter.frames.is_empty());
}

#[test]
fn the_compositor_closing_the_window_cancels() {
    let mut screen = launcher(&["a"]);
    let mut platform = ScriptedPlatform::new(vec![vec![typed('a')]]);
    let mut painter = FakePainter::fitting(5);
    assert_eq!(run(&mut screen, &mut platform, &mut painter).unwrap(), None);
    assert_eq!(platform.waits, 2);
}

#[test]
fn enter_with_nothing_to_choose_keeps_the_launcher_open() {
    let mut screen = launcher(&["alpha"]);
    let mut platform =
        ScriptedPlatform::new(vec![vec![typed('z'), key(KEY_ENTER)], vec![key(KEY_ENTER)]]);
    let mut painter = FakePainter::fitting(5);
    // Enter in the same batch as the "z" that filters everything away: nothing to choose.
    assert_eq!(run(&mut screen, &mut platform, &mut painter).unwrap(), None);

    let mut screen = launcher(&["alpha"]);
    let mut platform = ScriptedPlatform::new(vec![vec![typed('z')], vec![key(KEY_ENTER)]]);
    assert_eq!(run(&mut screen, &mut platform, &mut painter).unwrap(), None);
    assert_eq!(
        platform.waits, 3,
        "Enter matched nothing; the script ran out"
    );
}

#[test]
fn ctrl_v_asks_the_platform_for_the_clipboard() {
    let mut screen = launcher(&["paste"]);
    let mut platform = ScriptedPlatform::new(vec![
        vec![ctrl(KEY_V)],
        vec![Event::Paste("pa".to_owned()), Event::PasteEnd],
        vec![key(KEY_ENTER)],
    ]);
    let mut painter = FakePainter::fitting(5);
    let choice = run(&mut screen, &mut platform, &mut painter).unwrap();
    assert_eq!(platform.pastes, 1);
    assert_eq!(painter.frames.last().unwrap().input, "pa");
    assert_eq!(choice, Some(Choice::Result("paste".to_owned())));
}

#[test]
fn a_failing_platform_ends_the_loop_with_its_error() {
    let mut screen = launcher(&["a"]);
    let mut platform = ScriptedPlatform::new(vec![vec![typed('a')]]);
    platform.fail_after = Some(1);
    let mut painter = FakePainter::fitting(5);
    let err = run(&mut screen, &mut platform, &mut painter).unwrap_err();
    assert!(matches!(err, RunError::Connection(_)));
}

/// Keys that arrive while the loop is busy (fast typing, a slow draw) come in one batch with
/// their Enter. Enter used to choose from the list as last drawn, before the batch's typing
/// filtered it: "gi⏎" in one batch launched firefox, the first entry.
#[test]
fn enter_chooses_from_the_list_its_batch_typed() {
    let mut screen = launcher(&["firefox", "foot", "gimp"]);
    let mut platform = ScriptedPlatform::new(vec![vec![typed('g'), typed('i'), key(KEY_ENTER)]]);
    let mut painter = FakePainter::fitting(5);
    let choice = run(&mut screen, &mut platform, &mut painter).unwrap();
    assert_eq!(choice, Some(Choice::Result("gimp".to_owned())));

    // A key after Enter in the batch doesn't change what Enter chose.
    let mut screen = launcher(&["firefox", "foot", "gimp"]);
    let mut platform = ScriptedPlatform::new(vec![vec![
        typed('f'),
        typed('o'),
        key(KEY_ENTER),
        typed('x'),
    ]]);
    let choice = run(&mut screen, &mut platform, &mut painter).unwrap();
    assert_eq!(choice, Some(Choice::Result("foot".to_owned())));
}
