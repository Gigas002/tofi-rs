use tofi_rs_gui_ui::layout::find_match_position;

#[test]
fn empty_needle_returns_none() {
    assert_eq!(find_match_position("hello", ""), None);
}

#[test]
fn needle_not_in_haystack_returns_none() {
    assert_eq!(find_match_position("hello", "xyz"), None);
}

#[test]
fn exact_ascii_match() {
    assert_eq!(find_match_position("foo", "foo"), Some((0, 3)));
}

#[test]
fn case_insensitive_world() {
    assert_eq!(find_match_position("Hello World", "world"), Some((6, 11)));
}

#[test]
fn case_insensitive_fire() {
    assert_eq!(find_match_position("Firefox", "fire"), Some((0, 4)));
}

#[test]
fn match_in_middle() {
    assert_eq!(find_match_position("abcdef", "cd"), Some((2, 4)));
}

#[test]
fn needle_longer_than_haystack_returns_none() {
    assert_eq!(find_match_position("hi", "hello world"), None);
}

#[test]
fn unicode_haystack_match_is_some() {
    assert!(find_match_position("café", "afé").is_some());
}
