// The workspace denies unsafe code; tests draw into their own buffers (DECISIONS.md).
#![allow(unsafe_code)]

use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::Rect;

use super::*;

#[test]
fn frames_alternate_and_each_draws_into_its_own_half() {
    let (w, h) = (8u32, 4u32);
    let frame = (w * h * 4) as usize;
    let mut buf = vec![0u8; frame * 2];
    // SAFETY: buf outlives the canvas, dropped before buf is read.
    let mut canvas = unsafe { Canvas::new(buf.as_mut_ptr(), w, h, 120) }.unwrap();
    assert_eq!(
        canvas.ready_index(),
        1,
        "nothing drawn: frame 0 is drawn next"
    );
    canvas.render(|ctx, _| {
        ctx.set_paint(AlphaColor::<Srgb>::new([1.0, 0.0, 0.0, 1.0]));
        ctx.fill_rect(&Rect::new(0.0, 0.0, 8.0, 4.0));
    });
    assert_eq!(canvas.ready_index(), 0);
    canvas.flush();
    drop(canvas);

    // Pure opaque red in ARGB8888 little-endian is [B=0, G=0, R=255, A=255].
    #[cfg(target_endian = "little")]
    assert_eq!(&buf[0..4], &[0, 0, 255, 255]);
    assert!(buf[..frame].iter().any(|&b| b != 0), "frame 0 painted");
    assert!(buf[frame..].iter().all(|&b| b == 0), "frame 1 untouched");
}

#[test]
fn drawing_uses_logical_pixels() {
    let (w, h) = (8u32, 8u32);
    let mut buf = vec![0u8; (w * h * 4 * 2) as usize];
    // SAFETY: buf outlives the canvas.
    let mut canvas = unsafe { Canvas::new(buf.as_mut_ptr(), w, h, 240) }.unwrap();
    canvas.render(|ctx, _| {
        ctx.set_paint(AlphaColor::<Srgb>::new([1.0, 1.0, 1.0, 1.0]));
        ctx.fill_rect(&Rect::new(0.0, 0.0, 2.0, 2.0));
    });
    canvas.flush();
    drop(canvas);

    let alpha = |x: usize, y: usize| buf[(y * w as usize + x) * 4 + 3];
    assert_eq!(
        alpha(3, 3),
        255,
        "2 logical pixels are 4 physical at scale 2"
    );
    assert_eq!(alpha(4, 4), 0);
}

#[test]
fn invalid_dimensions_return_error_instead_of_panicking() {
    let mut buf = vec![0u8; 64];
    // SAFETY: pointer is valid; constructor rejects invalid dimensions before dereferencing.
    assert!(unsafe { Canvas::new(std::ptr::null_mut(), 8, 8, 120) }.is_err());
    assert!(unsafe { Canvas::new(buf.as_mut_ptr(), 0, 8, 120) }.is_err());
    assert!(unsafe { Canvas::new(buf.as_mut_ptr(), 8, 0, 120) }.is_err());
    assert!(unsafe { Canvas::new(buf.as_mut_ptr(), u32::from(u16::MAX) + 1, 8, 120) }.is_err());
}
