use super::*;

fn opaque(v: f32) -> Color {
    Color {
        r: v,
        g: v,
        b: v,
        a: 1.0,
    }
}

#[test]
fn a_text_theme_falls_back_field_by_field() {
    let fallback = ResolvedTextTheme {
        foreground_color: opaque(1.0),
        background_color: opaque(0.0),
        padding: Directional {
            top: 1,
            right: 2,
            bottom: 3,
            left: 4,
        },
        background_corner_radius: 5,
    };
    let theme = TextTheme {
        foreground_color: Some(opaque(0.5)),
        background_corner_radius: Some(9),
        ..TextTheme::default()
    };
    let resolved = theme.resolve(&fallback);
    assert_eq!(resolved.foreground_color, opaque(0.5));
    assert_eq!(resolved.background_color, opaque(0.0));
    assert_eq!(resolved.padding.left, 4);
    assert_eq!(resolved.background_corner_radius, 9);
}

#[test]
fn resolved_themes_inherit_alternate_from_default_result() {
    let custom = opaque(0.75);
    let look = Look {
        default_result_theme: TextTheme {
            foreground_color: Some(custom),
            background_corner_radius: Some(6),
            ..TextTheme::default()
        },
        ..Look::default()
    };
    let resolved = ResolvedThemes::from_look(&look);
    assert_eq!(resolved.default_result.foreground_color, custom);
    assert_eq!(resolved.alternate_result.foreground_color, custom);
    assert_eq!(resolved.alternate_result.background_corner_radius, 6);
    assert_eq!(resolved.prompt.foreground_color, look.foreground_color);
}

#[test]
fn the_default_look_shows_a_bar_cursor_and_the_run_prompt() {
    let look = Look::default();
    assert!(look.cursor_theme.show);
    assert_eq!(look.cursor_theme.style, CursorStyle::Bar);
    assert_eq!(look.prompt_text, "run: ");
    assert_eq!(look.hidden_character, "*");
}
