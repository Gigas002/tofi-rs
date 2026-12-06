use super::logical_px;
use crate::theme::UnitValue;

#[test]
fn pixels_are_divided_by_the_pixel_scale() {
    assert_eq!(logical_px(&UnitValue::pixels(400), 640, 1.0), 400);
    assert_eq!(logical_px(&UnitValue::pixels(400), 640, 2.0), 200);
    assert_eq!(logical_px(&UnitValue::pixels(400), 640, 1.5), 267);
}

#[test]
fn percentages_ignore_the_pixel_scale() {
    assert_eq!(logical_px(&UnitValue::percent(50), 640, 2.0), 320);
    assert_eq!(logical_px(&UnitValue::percent(50), 640, 1.0), 320);
}
