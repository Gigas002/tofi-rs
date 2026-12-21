use super::resolve_renderer;
use crate::settings::RendererKind;

#[test]
fn default_renderer_matches_compiled_features() {
    let result = resolve_renderer(None);
    if cfg!(feature = "cairo") {
        assert_eq!(result.unwrap(), RendererKind::Cairo);
    } else if cfg!(feature = "vello") {
        assert_eq!(result.unwrap(), RendererKind::Vello);
    } else {
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("no renderer is enabled"), "{msg}");
    }
}

#[test]
fn requesting_vello_succeeds_iff_compiled() {
    let result = resolve_renderer(Some(RendererKind::Vello));
    if cfg!(feature = "vello") {
        assert_eq!(result.unwrap(), RendererKind::Vello);
    } else {
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("--features vello"), "{msg}");
    }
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
