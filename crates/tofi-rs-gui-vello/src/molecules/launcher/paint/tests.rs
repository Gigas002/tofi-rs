use super::*;
use tofi_rs_gui_ui::tokens::look::Look;

#[test]
fn parley_backend_resolves_positive_font_metrics() {
    let look = Look::default();
    let themes = ResolvedThemes::from_look(&look);
    let (backend, cursor) =
        ParleyBackend::init(&look, &themes.input, look.background_color).unwrap();
    assert!(backend.default_line_height > 0.0);
    assert!(cursor.em_width > 0.0);
    assert!(cursor.underline_depth > 0.0);
    assert_eq!(cursor.thickness, 2);
}

#[test]
fn trailing_space_in_prompt_contributes_to_full_width() {
    let look = Look::default();
    let themes = ResolvedThemes::from_look(&look);
    let (mut backend, _) =
        ParleyBackend::init(&look, &themes.input, look.background_color).unwrap();
    let bare = backend.layout_text("run:", themes.prompt.foreground_color, None);
    let spaced = backend.layout_text("run: ", themes.prompt.foreground_color, None);
    assert!(
        spaced.full_width() > bare.full_width(),
        "trailing space should widen full_width ({} vs {})",
        spaced.full_width(),
        bare.full_width()
    );
}
