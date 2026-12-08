use vello_cpu::{Pixmap, RenderContext, Resources};

use super::*;
use tofi_rs_gui_ui::tokens::color::Color;

fn render_frame(look: &Look, w: u16, h: u16) -> Pixmap {
    let mut ctx = RenderContext::new(w, h);
    let mut resources = Resources::new();
    paint(&mut ctx, look, u32::from(w), u32::from(h));
    ctx.flush();
    let mut pixmap = Pixmap::new(w, h);
    ctx.render(&mut pixmap, &mut resources);
    pixmap
}

#[test]
fn rounded_corners_are_cleared() {
    let look = Look {
        corner_radius: 15,
        ..Look::default()
    };
    let pixmap = render_frame(&look, 40, 40);
    let data = pixmap.data();
    let alpha = |x: usize, y: usize| data[y * 40 + x].a;
    assert_eq!(alpha(0, 0), 0, "outside the rounded corner");
    assert_eq!(alpha(20, 20), 255, "the middle is painted");
}

#[test]
fn outline_border_and_background_bands_occupy_expected_pixels() {
    let look = Look {
        outline_width: 2,
        border_width: 3,
        corner_radius: 0,
        outline_color: Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        },
        border_color: Color {
            r: 0.0,
            g: 1.0,
            b: 0.0,
            a: 1.0,
        },
        background_color: Color {
            r: 0.0,
            g: 0.0,
            b: 1.0,
            a: 1.0,
        },
        ..Look::default()
    };
    let pixmap = render_frame(&look, 40, 40);
    let px = |x: usize, y: usize| pixmap.data()[y * 40 + x];

    // 0..2: outer outline (red)
    assert_eq!((px(0, 20).r, px(0, 20).g, px(0, 20).b), (255, 0, 0));
    // 2..5: border (green)
    assert_eq!((px(3, 20).r, px(3, 20).g, px(3, 20).b), (0, 255, 0));
    // 5..7: inner outline (red)
    assert_eq!((px(6, 20).r, px(6, 20).g, px(6, 20).b), (255, 0, 0));
    // 7..: interior background (blue)
    assert_eq!((px(20, 20).r, px(20, 20).g, px(20, 20).b), (0, 0, 255));
}

#[test]
fn translucent_background_does_not_bleed_into_border() {
    let look = Look {
        outline_width: 0,
        border_width: 4,
        corner_radius: 0,
        border_color: Color {
            r: 1.0,
            g: 0.0,
            b: 0.0,
            a: 0.5,
        },
        background_color: Color {
            r: 0.0,
            g: 0.0,
            b: 1.0,
            a: 0.5,
        },
        ..Look::default()
    };
    let pixmap = render_frame(&look, 30, 30);
    let px = |x: usize, y: usize| pixmap.data()[y * 30 + x];
    // Border pixel should have zero blue from the background.
    assert_eq!(px(1, 15).b, 0);
    assert!(px(1, 15).r > 100);
    // Interior pixel should have zero red from the border.
    assert_eq!(px(15, 15).r, 0);
    assert!(px(15, 15).b > 100);
}
