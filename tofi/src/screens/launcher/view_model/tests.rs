use super::*;

#[test]
fn the_frame_shows_the_entry_as_it_is() {
    let entry = Entry {
        input: "fo".to_owned(),
        cursor_position: 1,
        results: vec![
            "foot".to_owned(),
            "firefox".to_owned(),
            "fortune".to_owned(),
        ],
        first_result: 1,
        selection: 1,
        ..Entry::default()
    };
    let frame = frame(&entry);
    assert_eq!(frame.input, "fo");
    assert_eq!(frame.cursor_position, 1);
    assert_eq!(frame.results.len(), 3);
    assert_eq!((frame.first_result, frame.selection), (1, 1));
}
