use cairo::{Context, Format, ImageSurface};

use super::*;

fn context(w: i32, h: i32) -> (ImageSurface, Context) {
    let surface = ImageSurface::create(Format::ARgb32, w, h).unwrap();
    let cr = Context::new(&surface).unwrap();
    (surface, cr)
}

#[test]
fn the_clip_is_inset_by_outline_border_and_padding() {
    let (_s, cr) = context(200, 100);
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
    // Inset 2 * 2 + 3 = 7 on each side, then the padding.
    assert_eq!(
        clip(&cr, &look, 200, 100),
        (17, 11, 200 - 14 - 16, 100 - 14 - 12)
    );
}

#[test]
fn without_clip_to_padding_the_padding_stays_drawable() {
    let (_s, cr) = context(200, 100);
    let look = Look {
        border_width: 0,
        outline_width: 0,
        padding_left: 10,
        clip_to_padding: false,
        ..Look::default()
    };
    assert_eq!(clip(&cr, &look, 200, 100), (0, 0, 200, 100));
}

#[test]
fn rounded_corners_are_cleared() {
    let (mut surface, cr) = context(40, 40);
    let look = Look {
        corner_radius: 15,
        ..Look::default()
    };
    paint(&cr, &look, 40, 40).unwrap();
    drop(cr);
    let stride = surface.stride() as usize;
    let data = surface.data().unwrap();
    let alpha = |x: usize, y: usize| data[y * stride + x * 4 + 3];
    assert_eq!(alpha(0, 0), 0, "outside the rounded corner");
    assert_eq!(alpha(20, 20), 255, "the middle is painted");
}
