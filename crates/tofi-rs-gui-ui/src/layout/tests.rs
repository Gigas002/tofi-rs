use super::*;

#[test]
fn clip_geometry_insets_by_outline_border_and_padding() {
    let look = Look {
        border_width: 3,
        outline_width: 2,
        padding_left: 10,
        padding_right: 6,
        padding_top: 4,
        padding_bottom: 8,
        corner_radius: 0,
        clip_to_padding: true,
        ..Look::default()
    };
    let g = clip_geometry(&look, 200, 100);
    // Inset 2 * 2 + 3 = 7 on each side, then the padding.
    assert_eq!(
        g.clip(),
        Clip {
            x: 17,
            y: 11,
            width: 200 - 14 - 16,
            height: 100 - 14 - 12,
        }
    );
    assert_eq!(g.text_x, g.clip_x);
    assert_eq!(g.text_y, g.clip_y);
}

#[test]
fn without_clip_to_padding_the_padding_offsets_text_origin_only() {
    let look = Look {
        border_width: 0,
        outline_width: 0,
        padding_left: 10,
        padding_top: 5,
        clip_to_padding: false,
        ..Look::default()
    };
    let g = clip_geometry(&look, 200, 100);
    assert_eq!(
        g.clip(),
        Clip {
            x: 0,
            y: 0,
            width: 200,
            height: 100,
        }
    );
    assert_eq!(g.text_x, 10.0);
    assert_eq!(g.text_y, 5.0);
}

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
fn case_insensitive_match() {
    assert_eq!(find_match_position("Hello World", "world"), Some((6, 11)));
    assert_eq!(find_match_position("Firefox", "fire"), Some((0, 4)));
    assert_eq!(find_match_position("abcdef", "cd"), Some((2, 4)));
}

#[test]
fn needle_longer_than_haystack_returns_none() {
    assert_eq!(find_match_position("hi", "hello world"), None);
}

#[test]
fn unicode_match_returns_valid_char_boundaries() {
    let (s, e) = find_match_position("café", "afé").unwrap();
    assert_eq!(&"café"[s..e], "afé");
    // Turkish dotted capital I expands to 2 codepoints when lowercased; must not panic.
    if let Some((s, e)) = find_match_position("İzmir", "zmir") {
        assert!("İzmir".is_char_boundary(s));
        assert!("İzmir".is_char_boundary(e));
    }
}
