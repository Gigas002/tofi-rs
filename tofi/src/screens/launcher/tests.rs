use std::path::PathBuf;

use super::*;

pub(crate) fn options() -> Options {
    Options {
        drun: false,
        require_match: true,
        algorithm: MatchingAlgorithm::Normal,
        auto_accept_single: false,
        show_cursor: true,
    }
}

/// A launcher over `items`, in dmenu mode.
pub(crate) fn screen(items: &[&str]) -> LauncherScreen {
    let all = items.iter().map(|&s| s.to_owned()).collect();
    LauncherScreen::new(all, Vec::new(), options())
}

fn app(name: &str) -> DesktopEntry {
    DesktopEntry {
        id: format!("{name}.desktop"),
        name: name.to_owned(),
        path: PathBuf::from(format!("/apps/{name}.desktop")),
        keywords: String::new(),
        exec: name.to_lowercase(),
        icon: String::new(),
        terminal: false,
    }
}

#[test]
fn it_starts_with_every_entry_and_nothing_typed() {
    let screen = screen(&["b", "a"]);
    assert_eq!(screen.entry.results, ["b", "a"]);
    assert!(screen.entry.input.is_empty());
    assert!(!screen.redraw && !screen.submit && !screen.close);
}

#[test]
fn a_changed_query_filters_again_and_navigation_does_not() {
    let mut screen = screen(&["firefox", "foot", "gimp"]);
    screen.entry.input = "fo".to_owned();
    screen.refilter();
    assert_eq!(screen.entry.results, ["foot", "firefox"]);
    // Changing the results by hand shows whether a refilter happened.
    screen.entry.results.clear();
    screen.refilter();
    assert!(screen.entry.results.is_empty(), "same query: no new list");
}

#[test]
fn enter_chooses_the_selected_result() {
    let mut screen = screen(&["a", "b", "c"]);
    screen.entry.selection = 1;
    screen.submit = true;
    assert_eq!(screen.take_choice(), Some(Choice::Result("b".to_owned())));
    assert!(!screen.submit);
}

#[test]
fn with_no_match_the_typed_text_is_chosen_unless_a_match_is_required() {
    let mut screen = LauncherScreen::new(
        Vec::new(),
        Vec::new(),
        Options {
            require_match: false,
            ..options()
        },
    );
    screen.entry.input = "zeta".to_owned();
    assert_eq!(screen.take_choice(), Some(Choice::Input("zeta".to_owned())));

    let mut screen = LauncherScreen::new(Vec::new(), Vec::new(), options());
    screen.entry.input = "zeta".to_owned();
    assert_eq!(screen.take_choice(), None);
}

#[test]
fn in_drun_mode_the_app_is_chosen_and_typed_text_never() {
    let apps = vec![app("Firefox"), app("Foot")];
    let names = apps.iter().map(|a| a.name.clone()).collect();
    let drun = Options {
        drun: true,
        require_match: false,
        ..options()
    };
    let mut screen = LauncherScreen::new(names, apps, drun);
    screen.entry.selection = 1;
    let Some(Choice::App { name, entry }) = screen.take_choice() else {
        panic!("an app is chosen");
    };
    assert_eq!((name.as_str(), entry.exec.as_str()), ("Foot", "foot"));

    screen.entry.results.clear();
    assert_eq!(screen.take_choice(), None);
}

#[test]
fn a_result_with_no_desktop_entry_chooses_nothing() {
    let drun = Options {
        drun: true,
        ..options()
    };
    let mut screen = LauncherScreen::new(vec!["Ghost".to_owned()], Vec::new(), drun);
    assert_eq!(screen.take_choice(), None);
}
