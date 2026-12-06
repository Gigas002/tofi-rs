use super::*;

#[test]
fn the_error_names_what_failed() {
    assert_eq!(
        Error::Wayland("wl_shm not advertised".to_owned()).to_string(),
        "Wayland error: wl_shm not advertised"
    );
}
