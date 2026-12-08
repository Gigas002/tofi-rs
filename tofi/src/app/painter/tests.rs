use super::resolve_renderer;
use crate::settings::RendererKind;

#[test]
fn default_renderer_matches_compiled_features() {
    let result = resolve_renderer(None);
    if cfg!(feature = "cairo") {
        assert_eq!(result.unwrap(), RendererKind::Cairo);
    } else {
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("no renderer is enabled"), "{msg}");
    }
}

#[test]
fn requesting_uncompiled_vello_names_the_feature() {
    let err = resolve_renderer(Some(RendererKind::Vello)).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("vello"), "{msg}");
    assert!(msg.contains("--features vello"), "{msg}");
}

#[test]
fn requesting_cairo_succeeds_iff_compiled() {
    let result = resolve_renderer(Some(RendererKind::Cairo));
    if cfg!(feature = "cairo") {
        assert_eq!(result.unwrap(), RendererKind::Cairo);
    } else {
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("--features cairo"), "{msg}");
    }
}
