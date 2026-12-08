//! The real [`Painter`]: selects and wraps the active design-system renderer backend.

// The workspace denies unsafe code; backends draw into the shared-memory buffer through
// a raw pointer owned by the Wayland platform for the whole run (DECISIONS.md).
#![allow(unsafe_code)]

use tofi_rs_gui_ui::layout::Frame;
use tofi_rs_gui_ui::tokens::look::Look;

use crate::error::RunError;
use crate::screens::launcher::view::Painter;
use crate::settings::RendererKind;

#[cfg(test)]
mod tests;

/// Resolve the renderer to use from an optional explicit request and the compiled features.
///
/// Defaults to Cairo when both backends are compiled, or the sole compiled backend when
/// only one is enabled.
///
/// # Errors
///
/// When the requested backend is not compiled into this binary, or when no renderer
/// feature was enabled at all.
pub(crate) fn resolve_renderer(requested: Option<RendererKind>) -> Result<RendererKind, RunError> {
    let has_cairo = cfg!(feature = "cairo");
    let has_vello = cfg!(feature = "vello");

    match requested {
        Some(RendererKind::Cairo) if has_cairo => Ok(RendererKind::Cairo),
        Some(RendererKind::Vello) if has_vello => Ok(RendererKind::Vello),
        Some(kind) => Err(RunError::Renderer(format!(
            "renderer {:?} is not enabled in this build; rebuild with --features {}",
            kind.as_str(),
            kind.as_str(),
        ))),
        None if has_cairo => Ok(RendererKind::Cairo),
        None if has_vello => Ok(RendererKind::Vello),
        None => Err(RunError::Renderer(
            "no renderer is enabled in this build; rebuild with --features cairo or --features vello"
                .to_owned(),
        )),
    }
}

/// Active renderer backend drawing into the window's double-buffered SHM pool.
pub(crate) enum ActivePainter {
    /// Default Cairo + Pango renderer.
    #[cfg(feature = "cairo")]
    Cairo(Box<tofi_rs_gui_cairo::molecules::launcher::Launcher>),
    /// Opt-in pure-Rust `vello_cpu` + Parley renderer.
    #[cfg(feature = "vello")]
    Vello(Box<tofi_rs_gui_vello::molecules::launcher::Launcher>),
}

impl ActivePainter {
    /// Initialise the chosen renderer over `data` (two `width × height` ARGB8888 frames).
    ///
    /// # Safety
    ///
    /// `data` must point to at least `width × height × 4 × 2` bytes that stay valid,
    /// writable, and not otherwise aliased for the painter's whole life.
    pub(crate) unsafe fn new(
        kind: RendererKind,
        data: *mut u8,
        width: u32,
        height: u32,
        scale_numerator: u32,
        logical: (u32, u32),
        look: Look,
    ) -> Result<Self, RunError> {
        #[cfg(not(any(feature = "cairo", feature = "vello")))]
        let _ = (data, width, height, scale_numerator, logical, look);

        match kind {
            #[cfg(feature = "cairo")]
            RendererKind::Cairo => {
                // SAFETY: caller upholds the SHM pool lifetime and non-aliasing invariant.
                let launcher = unsafe {
                    tofi_rs_gui_cairo::molecules::launcher::Launcher::new(
                        data,
                        width,
                        height,
                        scale_numerator,
                        logical,
                        look,
                    )
                }
                .map_err(RunError::Draw)?;
                Ok(Self::Cairo(Box::new(launcher)))
            }
            #[cfg(feature = "vello")]
            RendererKind::Vello => {
                // SAFETY: caller upholds the SHM pool lifetime and non-aliasing invariant.
                let launcher = unsafe {
                    tofi_rs_gui_vello::molecules::launcher::Launcher::new(
                        data,
                        width,
                        height,
                        scale_numerator,
                        logical,
                        look,
                    )
                }
                .map_err(RunError::Draw)?;
                Ok(Self::Vello(Box::new(launcher)))
            }
            #[allow(unreachable_patterns)]
            other => Err(RunError::Renderer(format!(
                "renderer {:?} is not enabled in this build; rebuild with --features {}",
                other.as_str(),
                other.as_str(),
            ))),
        }
    }

    /// The frame drawn last, ready to be presented: 0 or 1.
    pub(crate) fn ready_index(&self) -> usize {
        match self {
            #[cfg(feature = "cairo")]
            Self::Cairo(l) => l.ready_index(),
            #[cfg(feature = "vello")]
            Self::Vello(l) => l.ready_index(),
            #[cfg(not(any(feature = "cairo", feature = "vello")))]
            _ => unreachable!(),
        }
    }
}

impl Painter for ActivePainter {
    fn paint(&mut self, frame: &Frame<'_>) -> usize {
        #[cfg(not(any(feature = "cairo", feature = "vello")))]
        let _ = frame;
        match self {
            #[cfg(feature = "cairo")]
            Self::Cairo(l) => {
                let drawn = l.draw(frame);
                l.flush();
                drawn
            }
            #[cfg(feature = "vello")]
            Self::Vello(l) => {
                let drawn = l.draw(frame);
                l.flush();
                drawn
            }
            #[cfg(not(any(feature = "cairo", feature = "vello")))]
            _ => unreachable!(),
        }
    }
}
