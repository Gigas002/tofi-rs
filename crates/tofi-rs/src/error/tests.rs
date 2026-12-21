use super::*;

#[test]
fn each_error_names_what_failed() {
    assert_eq!(
        RunError::Lock(tofi_rs_core::Error::InvalidValue(
            "no runtime dir".to_owned()
        ))
        .to_string(),
        "cannot check for another running tofi: Invalid value: no runtime dir"
    );
}

#[cfg(feature = "wayland")]
#[test]
fn wayland_errors_say_which_step_failed() {
    let e = || tofi_rs_wayland::Error::Wayland("wl_shm not advertised".to_owned());
    assert_eq!(
        RunError::Connect(e()).to_string(),
        "cannot connect to Wayland: Wayland error: wl_shm not advertised"
    );
    assert_eq!(
        RunError::Window(e()).to_string(),
        "cannot create the window: Wayland error: wl_shm not advertised"
    );
    assert_eq!(
        RunError::Connection("Broken pipe".to_owned()).to_string(),
        "the Wayland connection failed: Broken pipe"
    );
}
