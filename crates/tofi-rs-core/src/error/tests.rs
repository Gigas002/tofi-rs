use super::*;

#[test]
fn each_error_names_what_failed() {
    let io: Error = std::io::Error::from(std::io::ErrorKind::NotFound).into();
    assert!(io.to_string().starts_with("I/O error: "));
    assert_eq!(
        Error::InvalidValue("size -1".to_owned()).to_string(),
        "Invalid value: size -1"
    );
    assert_eq!(
        Error::NotSupported("paste".to_owned()).to_string(),
        "Not supported: paste"
    );
}

#[test]
fn invalid_utf8_converts_with_its_cause() {
    // Built at run time, so the compiler can't tell it is invalid.
    let bytes: Vec<u8> = std::iter::once(0xff).collect();
    let err: Error = std::str::from_utf8(&bytes).unwrap_err().into();
    assert!(matches!(err, Error::Utf8(_)));
    assert!(err.to_string().starts_with("UTF-8 error: "));
}
