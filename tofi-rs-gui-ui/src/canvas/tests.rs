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
    canvas.context().set_source_rgba(1.0, 0.0, 0.0, 1.0);
    canvas.context().paint().unwrap();
    canvas.flip();
    assert_eq!(canvas.ready_index(), 0);
    canvas.flush();
    drop(canvas);
    assert!(buf[..frame].iter().any(|&b| b != 0), "frame 0 painted");
    assert!(buf[frame..].iter().all(|&b| b == 0), "frame 1 untouched");
}

#[test]
fn drawing_uses_logical_pixels() {
    let (w, h) = (8u32, 8u32);
    let mut buf = vec![0u8; (w * h * 4 * 2) as usize];
    // SAFETY: buf outlives the canvas.
    let canvas = unsafe { Canvas::new(buf.as_mut_ptr(), w, h, 240) }.unwrap();
    let cr = canvas.context();
    cr.rectangle(0.0, 0.0, 2.0, 2.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
    cr.fill().unwrap();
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
