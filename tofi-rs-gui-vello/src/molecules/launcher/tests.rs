//! Unit tests for the vello_cpu + Parley launcher: drawing into memory, no display needed.

// The workspace denies unsafe code; tests draw into their own buffers (DECISIONS.md).
#![allow(unsafe_code)]

use tofi_rs_gui_ui::Result;
use tofi_rs_gui_ui::tokens::color::Color;
use tofi_rs_gui_ui::tokens::look::{CursorStyle, CursorTheme, Directional, Look, TextTheme};

use super::{Frame, Launcher};

struct Harness {
    launcher: Launcher,
    input: String,
    cursor_position: usize,
    results: Vec<String>,
    selection: usize,
    first_result: usize,
    num_results_drawn: usize,
}

impl Harness {
    /// # Safety
    ///
    /// As [`Launcher::new`].
    unsafe fn new(data: *mut u8, w: u32, h: u32, scale: u32, look: Look) -> Result<Self> {
        let logical = |n: u32| ((f64::from(n)) * (120.0 / f64::from(scale)) + 1e-6).round() as u32;
        // SAFETY: caller's guarantee passed on.
        let launcher = unsafe { Launcher::new(data, w, h, scale, (logical(w), logical(h)), look) }?;
        Ok(Self {
            launcher,
            input: String::new(),
            cursor_position: 0,
            results: Vec::new(),
            selection: 0,
            first_result: 0,
            num_results_drawn: 0,
        })
    }

    fn update(&mut self) {
        self.num_results_drawn = self.launcher.draw(&Frame {
            input: &self.input,
            cursor_position: self.cursor_position,
            results: &self.results,
            first_result: self.first_result,
            selection: self.selection,
        });
    }

    fn flush(&self) {
        self.launcher.flush();
    }

    fn ready_index(&self) -> usize {
        self.launcher.ready_index()
    }
}

fn make_buf(w: u32, h: u32) -> Vec<u8> {
    vec![0u8; (w * h * 4 * 2) as usize]
}

fn make_entry(buf: &mut Vec<u8>, w: u32, h: u32) -> Harness {
    let config = Look {
        font_name: "Sans".into(),
        font_size: 18,
        border_width: 2,
        outline_width: 1,
        padding_top: 4,
        padding_bottom: 4,
        padding_left: 4,
        padding_right: 4,
        clip_to_padding: true,
        prompt_text: "> ".into(),
        ..Look::default()
    };
    // SAFETY: buf outlives the returned launcher; no aliasing.
    unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Launcher::new") }
}

#[test]
fn entry_new_writes_pixels() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let entry = make_entry(&mut buf, w, h);
    entry.flush();
    drop(entry);
    assert!(
        buf.iter().any(|&b| b != 0),
        "Launcher::new should paint non-zero pixels"
    );
}

#[test]
fn clip_rect_is_inset() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let entry = make_entry(&mut buf, w, h);
    assert!(entry.launcher.clip().width < w);
    assert!(entry.launcher.clip().height < h);
}

#[test]
fn entry_update_with_input_changes_pixels() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);
    let before = buf.clone();

    entry.input = "hello world".into();
    entry.cursor_position = entry.input.chars().count();
    entry.update();
    entry.flush();
    drop(entry);

    assert_ne!(buf, before, "typing text should change rendered pixels");
}

#[test]
fn entry_update_with_results_auto_fits_vertical_list() {
    let (w, h) = (600u32, 400u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);

    entry.results = vec!["alpha".into(), "beta".into(), "gamma".into()];
    entry.selection = 1;
    entry.update();
    entry.flush();

    assert_eq!(entry.num_results_drawn, 3);
}

#[test]
fn vertical_overflow_stops_at_clip_height() {
    let (w, h) = (400u32, 120u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);
    entry.results = (0..50).map(|i| format!("item-{i}")).collect();
    entry.update();
    assert!(
        entry.num_results_drawn > 0 && entry.num_results_drawn < 50,
        "expected partial fit, got {}",
        entry.num_results_drawn
    );
}

#[test]
fn horizontal_overflow_stops_at_clip_width() {
    let (w, h) = (320u32, 80u32);
    let mut buf = make_buf(w, h);
    let config = Look {
        font_name: "Sans".into(),
        font_size: 16,
        border_width: 2,
        outline_width: 1,
        horizontal: true,
        result_spacing: 12,
        num_results: 0,
        ..Look::default()
    };
    // SAFETY: buf outlives entry.
    let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).unwrap() };
    entry.results = (0..20).map(|i| format!("entry-{i}")).collect();
    entry.update();
    assert!(
        entry.num_results_drawn > 0 && entry.num_results_drawn < 20,
        "expected partial horizontal fit, got {}",
        entry.num_results_drawn
    );
}

#[test]
fn entry_scale_2x() {
    let (pw, ph) = (800u32, 400u32);
    let mut buf = make_buf(pw, ph);
    let config = Look {
        border_width: 0,
        outline_width: 0,
        padding_top: 0,
        padding_bottom: 0,
        padding_left: 0,
        padding_right: 0,
        ..Look::default()
    };
    // SAFETY: buf lives longer than the entry.
    let entry = unsafe { Harness::new(buf.as_mut_ptr(), pw, ph, 240, config).unwrap() };
    assert_eq!(entry.launcher.clip().width, pw / 2);
    assert_eq!(entry.launcher.clip().height, ph / 2);
}

#[test]
fn ready_index_is_complement() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);
    assert_eq!(entry.ready_index(), 0);
    entry.update();
    assert_eq!(entry.ready_index(), 1);
    entry.update();
    assert_eq!(entry.ready_index(), 0);
}

#[test]
fn hide_input_and_placeholder_render_without_panic() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let config = Look {
        font_name: "Sans".into(),
        font_size: 18,
        placeholder_text: "type here...".into(),
        hide_input: true,
        hidden_character: "•".into(),
        ..Look::default()
    };
    // SAFETY: buf outlives entry.
    let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).unwrap() };
    entry.update(); // placeholder
    entry.input = "secret".into();
    entry.cursor_position = 3;
    entry.update(); // hidden chars + middle cursor
    entry.flush();
    drop(entry);
    assert!(buf.iter().any(|&b| b != 0));
}

#[test]
fn selection_highlight_and_themed_backgrounds_render() {
    let (w, h) = (600u32, 400u32);
    let mut buf = make_buf(w, h);
    let config = Look {
        font_name: "Sans".into(),
        font_size: 18,
        num_results: 5,
        selection_highlight_color: Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        },
        selection_theme: TextTheme {
            background_color: Some(Color {
                r: 0.2,
                g: 0.4,
                b: 0.8,
                a: 1.0,
            }),
            padding: Some(Directional {
                top: 2,
                right: -1,
                bottom: 2,
                left: -1,
            }),
            background_corner_radius: Some(6),
            ..TextTheme::default()
        },
        prompt_theme: TextTheme {
            background_color: Some(Color {
                r: 0.3,
                g: 0.3,
                b: 0.3,
                a: 1.0,
            }),
            padding: Some(Directional {
                top: 2,
                right: 4,
                bottom: 2,
                left: 4,
            }),
            ..TextTheme::default()
        },
        ..Look::default()
    };
    // SAFETY: buf outlives entry.
    let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).unwrap() };
    entry.input = "ell".into();
    entry.results = vec!["hello".into(), "world".into(), "shell".into()];
    entry.selection = 0;
    entry.update();
    entry.flush();
    assert_eq!(entry.num_results_drawn, 3);
}

#[test]
fn bar_block_and_underscore_cursors_all_render() {
    for style in [
        CursorStyle::Bar,
        CursorStyle::Block,
        CursorStyle::Underscore,
    ] {
        let (w, h) = (400u32, 200u32);
        let mut buf = make_buf(w, h);
        let config = Look {
            font_name: "Sans".into(),
            font_size: 18,
            cursor_theme: CursorTheme {
                style,
                corner_radius: 2,
                show: true,
                ..CursorTheme::default()
            },
            ..Look::default()
        };
        // SAFETY: buf outlives entry.
        let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).unwrap() };
        entry.input = "abc".into();
        for pos in [0, 1, 3] {
            entry.cursor_position = pos;
            entry.update();
        }
        entry.flush();
        drop(entry);
        assert!(buf.iter().any(|&b| b != 0));
    }
}

#[test]
fn font_features_variations_and_hinting_toggle_render() {
    for hint_font in [true, false] {
        let (w, h) = (400u32, 160u32);
        let mut buf = make_buf(w, h);
        let config = Look {
            font_name: "Sans Bold".into(),
            font_size: 16,
            font_features: "liga 0, kern 1".into(),
            font_variations: "wght 600".into(),
            hint_font,
            ..Look::default()
        };
        // SAFETY: buf outlives entry.
        let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 180, config).unwrap() };
        entry.input = "office".into();
        entry.results = vec!["firefox".into(), "files".into()];
        entry.update();
        entry.flush();
        drop(entry);
        assert!(buf.iter().any(|&b| b != 0));
    }
}

#[test]
fn unicode_multibyte_input_and_clip_to_padding_false_render_cleanly() {
    let (w, h) = (400u32, 160u32);
    let mut buf = make_buf(w, h);
    let config = Look {
        font_name: "Sans".into(),
        font_size: 16,
        clip_to_padding: false,
        cursor_theme: CursorTheme {
            style: CursorStyle::Block,
            show: true,
            ..CursorTheme::default()
        },
        ..Look::default()
    };
    // SAFETY: buf outlives entry.
    let mut entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).unwrap() };
    assert!(!entry.launcher.look().clip_to_padding);
    entry.input = "café 日本語".into();
    // Place cursor across multi-byte codepoints and past end (clamped safely).
    for pos in [0, 3, 4, 6, 99] {
        entry.cursor_position = pos;
        entry.update();
    }
    entry.first_result = 10; // out of bounds for empty results: must return 0 safely
    entry.update();
    assert_eq!(entry.num_results_drawn, 0);
}
