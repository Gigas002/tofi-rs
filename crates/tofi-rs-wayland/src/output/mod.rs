//! The outputs (monitors): name, mode, scale and transform, and their logical size.

use wayland_client::protocol::wl_output;

// ── OutputInfo ───────────────────────────────────────────────────────────────

/// Information about a bound `wl_output`.
///
/// Kept up to date from sctk's output state.  `name` is empty for compositors
/// that advertise `wl_output` < version 4.
#[derive(Debug, Clone)]
pub struct OutputInfo {
    /// The underlying output proxy; kept for surface binding.
    pub output: wl_output::WlOutput,
    /// Human-readable output name (e.g. `"HDMI-A-1"`); empty pre-v4.
    pub name: String,
    /// Integer scale factor reported by the compositor.
    pub scale: i32,
    /// Pixel width of the current mode.
    pub width: i32,
    /// Pixel height of the current mode.
    pub height: i32,
    /// Output transform (rotation/flip).
    ///
    /// When this is `_90`, `_270`, `Flipped90`, or `Flipped270` the physical
    /// width and height are swapped relative to the logical output rectangle.
    pub transform: wl_output::Transform,
    /// Logical size from `zxdg_output_v1`, when the compositor offers it.
    pub(crate) xdg_logical_size: Option<(i32, i32)>,
}

impl OutputInfo {
    /// The output as sctk's output state describes it: the current mode, and the
    /// logical size from `zxdg_output_v1` when the compositor has it.
    pub(crate) fn from_sctk(
        output: wl_output::WlOutput,
        info: &smithay_client_toolkit::output::OutputInfo,
    ) -> Self {
        let (width, height) = info
            .modes
            .iter()
            .find(|m| m.current)
            .map_or((0, 0), |m| m.dimensions);
        Self {
            output,
            name: info.name.clone().unwrap_or_default(),
            scale: info.scale_factor,
            width,
            height,
            transform: info.transform,
            xdg_logical_size: info.logical_size,
        }
    }

    /// The current mode's size in physical pixels, as the output is rotated.
    pub fn physical_size(&self) -> (u32, u32) {
        rotated_size(self.width, self.height, self.transform)
    }

    /// The output's size in logical pixels: the unit of layer-surface sizes
    /// and margins.
    ///
    /// Taken from `zxdg_output_v1` when available, since only it knows a
    /// fractional scale; otherwise the physical size divided by the integer
    /// `wl_output` scale.
    pub fn logical_size(&self) -> (u32, u32) {
        logical_size(self.physical_size(), self.scale, self.xdg_logical_size)
    }
}

/// `width`×`height` of a mode, swapped when `transform` rotates by 90°/270°.
pub(crate) fn rotated_size(width: i32, height: i32, transform: wl_output::Transform) -> (u32, u32) {
    let (w, h) = (width.max(0) as u32, height.max(0) as u32);
    match transform {
        wl_output::Transform::_90
        | wl_output::Transform::_270
        | wl_output::Transform::Flipped90
        | wl_output::Transform::Flipped270 => (h, w),
        _ => (w, h),
    }
}

/// The logical size: `xdg` when known, else `physical` / `scale`.
pub(crate) fn logical_size(
    physical: (u32, u32),
    scale: i32,
    xdg: Option<(i32, i32)>,
) -> (u32, u32) {
    if let Some((w, h)) = xdg
        && w > 0
        && h > 0
    {
        return (w as u32, h as u32);
    }
    let scale = scale.max(1) as u32;
    (physical.0 / scale, physical.1 / scale)
}

#[cfg(test)]
mod tests;
