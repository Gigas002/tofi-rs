use super::*;

#[test]
fn each_error_names_what_failed() {
    assert_eq!(
        Error::Render("entry surface[0]: no memory".to_owned()).to_string(),
        "Renderer error: entry surface[0]: no memory"
    );
    assert_eq!(
        Error::InvalidColor("invalid color length 5 in \"12345\"".to_owned()).to_string(),
        "Invalid value: invalid color length 5 in \"12345\""
    );
}
