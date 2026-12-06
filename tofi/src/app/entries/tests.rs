#[cfg(feature = "history")]
use super::*;

#[cfg(feature = "history")]
#[test]
fn the_most_used_come_first_and_ties_keep_their_order() {
    let mut hist = crate::history::AppHistory::new();
    hist.add("c");
    hist.add("c");
    hist.add("b");
    let mut items: Vec<String> = ["a", "b", "c", "d"].map(str::to_owned).to_vec();
    sort_by_history(&mut items, &hist);
    assert_eq!(items, ["c", "b", "a", "d"]);
}

#[cfg(feature = "history")]
#[test]
fn dmenu_has_no_default_history_file() {
    assert_eq!(history_path(LaunchMode::Dmenu, None), None);
    assert_eq!(
        history_path(LaunchMode::Dmenu, Some("/h")),
        Some(std::path::PathBuf::from("/h"))
    );
}
