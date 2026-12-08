//! Unit tests for the launcher: drawing into memory, no display needed.

// The workspace denies unsafe code; the tests draw into their own buffers (DECISIONS.md).
#![allow(unsafe_code)]

use tofi_rs_gui_ui::Result;
use tofi_rs_gui_ui::tokens::look::Look;

use super::{Frame, Launcher};

/// A launcher with the state a test sets, drawn by [`Harness::update`].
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
        let logical = |n: u32| ((n as f64) * (120.0 / scale as f64) + 1e-6).round() as u32;
        // SAFETY: the caller's guarantee, passed on.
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

/// Allocate a double-buffered ARGB buffer and return (`Vec<u8>`, ptr).
fn make_buf(w: u32, h: u32) -> Vec<u8> {
    vec![0u8; (w * h * 4 * 2) as usize]
}

/// Minimal `Entry` with `400 × 200` physical pixels at 1× scale.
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
    // SAFETY: buf lives longer than the returned launcher; no aliasing.
    unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") }
}

// ── Tests ─────────────────────────────────────────────────────────────────

/// After `Entry::new` the buffer should not be entirely zero.
#[test]
fn entry_new_writes_pixels() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let entry = make_entry(&mut buf, w, h);
    entry.flush();
    drop(entry);

    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "Entry::new should paint non-zero pixels");
}

/// Clip dimensions must be strictly less than the physical frame.
#[test]
fn clip_rect_is_inset() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let entry = make_entry(&mut buf, w, h);

    assert!(
        entry.launcher.clip().width < w,
        "clip_width ({}) should be < width ({})",
        entry.launcher.clip().width,
        w
    );
    assert!(
        entry.launcher.clip().height < h,
        "clip_height ({}) should be < height ({})",
        entry.launcher.clip().height,
        h
    );
}

/// Updating the entry with input text should write pixels.
#[test]
fn entry_update_with_input_writes_pixels() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);

    entry.input = "hello world".into();
    entry.cursor_position = entry.input.chars().count();
    entry.update();
    entry.flush();

    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "entry_update should paint pixels");
}

/// Results should be tracked after an update.
#[test]
fn entry_update_with_results() {
    let (w, h) = (600u32, 400u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);

    entry.results = vec!["alpha".into(), "beta".into(), "gamma".into()];
    entry.selection = 1;
    entry.update();
    entry.flush();

    assert!(
        entry.num_results_drawn <= 3,
        "num_results_drawn should be ≤ result count"
    );
}

/// 2× scale produces logical dimensions half the physical.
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
    let entry =
        unsafe { Harness::new(buf.as_mut_ptr(), pw, ph, 240, config).expect("2× Entry::new") };

    // With no border/padding the clip should match logical dimensions.
    assert_eq!(entry.launcher.clip().width, pw / 2);
    assert_eq!(entry.launcher.clip().height, ph / 2);
}

/// Frames alternate: each draw makes the other frame ready.
#[test]
fn ready_index_is_complement() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let entry = make_entry(&mut buf, w, h);
    assert_eq!(
        entry.ready_index(),
        0,
        "the first frame is drawn at creation"
    );
    let mut entry = entry;
    entry.update();
    assert_eq!(entry.ready_index(), 1);
    entry.update();
    assert_eq!(entry.ready_index(), 0);
}

/// hide_input = true replaces text with hidden character.
#[test]
fn entry_update_hide_input() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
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
        hide_input: true,
        hidden_character: "*".into(),
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.input = "secret".into();
    entry.cursor_position = entry.input.chars().count();
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "hide_input should still paint pixels");
}

/// Selection highlight with non-transparent color triggers render_selected_result.
#[test]
fn entry_update_with_selection_highlight() {
    use tofi_rs_gui_ui::tokens::color::Color;
    let (w, h) = (600u32, 400u32);
    let mut buf = make_buf(w, h);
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
        num_results: 5,
        selection_highlight_color: Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        },
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.results = vec!["hello".into()];
    entry.selection = 0;
    entry.num_results_drawn = 1;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "selection highlight should paint pixels");
}

/// Horizontal layout renders without panic.
#[test]
fn entry_update_horizontal() {
    let (w, h) = (800u32, 100u32);
    let mut buf = make_buf(w, h);
    let config = Look {
        font_name: "Sans".into(),
        font_size: 16,
        border_width: 2,
        outline_width: 1,
        padding_top: 4,
        padding_bottom: 4,
        padding_left: 4,
        padding_right: 4,
        clip_to_padding: true,
        horizontal: true,
        num_results: 5,
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.results = vec!["alpha".into(), "beta".into(), "gamma".into()];
    entry.selection = 0;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "horizontal layout should paint pixels");
}

/// Non-zero cursor position renders correctly.
#[test]
fn entry_update_cursor_middle() {
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
    let mut entry = make_entry(&mut buf, w, h);
    entry.input = "hello".into();
    entry.cursor_position = 2;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "cursor in middle should paint pixels");
}

/// Block cursor style renders without panic.
#[test]
fn entry_update_block_cursor() {
    use tofi_rs_gui_ui::tokens::look::{CursorStyle, CursorTheme};
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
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
        cursor_theme: CursorTheme {
            style: CursorStyle::Block,
            show: true,
            ..CursorTheme::default()
        },
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.input = "abc".into();
    entry.cursor_position = 1;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "block cursor should paint pixels");
}

/// Underscore cursor style renders without panic.
#[test]
fn entry_update_underscore_cursor() {
    use tofi_rs_gui_ui::tokens::look::{CursorStyle, CursorTheme};
    let (w, h) = (400u32, 200u32);
    let mut buf = make_buf(w, h);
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
        cursor_theme: CursorTheme {
            style: CursorStyle::Underscore,
            show: true,
            ..CursorTheme::default()
        },
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.input = "abc".into();
    entry.cursor_position = 3;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(!all_zero, "underscore cursor should paint pixels");
}

/// Selection theme with a non-transparent background exercises the themed background path.
#[test]
fn entry_update_selection_theme_with_background() {
    use tofi_rs_gui_ui::tokens::color::Color;
    use tofi_rs_gui_ui::tokens::look::TextTheme;
    let (w, h) = (600u32, 400u32);
    let mut buf = make_buf(w, h);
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
        num_results: 5,
        selection_theme: TextTheme {
            background_color: Some(Color {
                r: 0.2,
                g: 0.4,
                b: 0.8,
                a: 1.0,
            }),
            ..TextTheme::default()
        },
        ..Look::default()
    };
    let mut entry =
        unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config).expect("Entry::new") };
    entry.results = vec!["one".into(), "two".into(), "three".into()];
    entry.selection = 1;
    entry.num_results_drawn = 3;
    entry.update();
    entry.flush();
    let all_zero = buf.iter().all(|&b| b == 0);
    assert!(
        !all_zero,
        "selection theme with background should paint pixels"
    );
}

mod hint {
    use super::*;
    fn hint_style(hint_font: bool) -> cairo::HintStyle {
        let (w, h) = (200u32, 100u32);
        let mut buf = vec![0u8; (w * h * 4 * 2) as usize];
        let config = Look {
            hint_font,
            ..Look::default()
        };
        // SAFETY: buf outlives the launcher, which is dropped at the end of this fn.
        let entry = unsafe { Harness::new(buf.as_mut_ptr(), w, h, 120, config) }.unwrap();
        use pango::glib::translate::ToGlibPtr as _;
        // SAFETY: the context is alive; the options it returns are owned by
        // it and only read here, before the launcher is dropped. pangocairo has
        // no safe getter for them.
        unsafe {
            let ctx: *mut pango::ffi::PangoContext = entry.launcher.pango.context.to_glib_none().0;
            let options = pangocairo::ffi::pango_cairo_context_get_font_options(ctx);
            if options.is_null() {
                return cairo::HintStyle::Default;
            }
            cairo::HintStyle::from(cairo::ffi::cairo_font_options_get_hint_style(options))
        }
    }

    #[test]
    fn hinting_is_left_to_fontconfig_by_default() {
        assert_eq!(hint_style(true), cairo::HintStyle::Default);
    }

    #[test]
    fn hint_font_false_turns_hinting_off() {
        assert_eq!(hint_style(false), cairo::HintStyle::None);
    }
}
