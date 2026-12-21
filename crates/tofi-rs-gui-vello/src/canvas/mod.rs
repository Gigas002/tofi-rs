//! A double-buffered canvas over memory the caller owns: two Wayland `ARGB8888` frames
//! side by side, rasterized in logical pixels by `vello_cpu`.

// The workspace denies unsafe code; the canvas writes rendered pixels into the caller's
// shared-memory pool through a raw pointer owned for the canvas's whole life (DECISIONS.md).
#![allow(unsafe_code)]

use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::Affine;
use vello_cpu::{
    PixelFormat, PixmapMut, RasterizerSettings, RenderContext, RenderMode, Resources, TargetInit,
};

use tofi_rs_gui_ui::{Error, Result};

#[cfg(test)]
mod tests;

/// Two frames to draw into in turn: while one is on screen, the next is rasterized into
/// the other.
pub struct Canvas {
    data: *mut u8,
    width: u16,
    height: u16,
    frame_bytes: usize,
    scale: f64,
    ctx: RenderContext,
    resources: Resources,
    /// Which frame is drawn into next (0 or 1).
    index: usize,
}

impl Canvas {
    /// A canvas over `data`: two frames of `width × height` physical pixels, one after the
    /// other, scaled by `scale_numerator / 120` so drawing uses logical pixels.
    ///
    /// # Errors
    ///
    /// When `width` or `height` is zero or exceeds `vello_cpu`'s `u16::MAX` limit, or when
    /// `data` is null or the buffer size overflows `usize`.
    ///
    /// # Safety
    ///
    /// `data` must point to at least `width × height × 4 × 2` bytes that stay valid,
    /// writable, and not otherwise aliased for the canvas's whole life.
    pub unsafe fn new(
        data: *mut u8,
        width: u32,
        height: u32,
        scale_numerator: u32,
    ) -> Result<Self> {
        if data.is_null() {
            return Err(Error::Render("vello canvas: null buffer pointer".into()));
        }
        if width == 0 || height == 0 {
            return Err(Error::Render(format!(
                "vello canvas: non-positive dimensions {width}×{height}"
            )));
        }
        let w = u16::try_from(width)
            .map_err(|_| Error::Render(format!("vello canvas: width {width} exceeds u16::MAX")))?;
        let h = u16::try_from(height).map_err(|_| {
            Error::Render(format!("vello canvas: height {height} exceeds u16::MAX"))
        })?;
        let frame_bytes = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| {
                Error::Render(format!("vello canvas: size overflow {width}×{height}"))
            })?;
        let _total_bytes = frame_bytes.checked_mul(2).ok_or_else(|| {
            Error::Render(format!("vello canvas: size overflow {width}×{height}"))
        })?;

        let scale = f64::from(scale_numerator) / 120.0;
        let ctx = RenderContext::new(w, h);
        let resources = Resources::new();

        Ok(Self {
            data,
            width: w,
            height: h,
            frame_bytes,
            scale,
            ctx,
            resources,
            index: 0,
        })
    }

    /// Physical-to-logical scale factor (`scale_numerator / 120.0`).
    pub(crate) fn scale(&self) -> f64 {
        self.scale
    }

    /// Clear the scene, set the logical-to-physical scale transform, let `draw` record
    /// commands, rasterize into the current back buffer, convert RGBA8 → ARGB8888, and
    /// flip buffers.
    pub(crate) fn render<R>(
        &mut self,
        draw: impl FnOnce(&mut RenderContext, &mut Resources) -> R,
    ) -> R {
        self.ctx.reset();
        self.ctx.set_transform(Affine::scale(self.scale));
        let out = draw(&mut self.ctx, &mut self.resources);
        self.ctx.flush();

        let offset = self.index * self.frame_bytes;
        // SAFETY: `Canvas::new` requires `data` to cover two contiguous frames of
        // `frame_bytes` bytes for the canvas's entire lifetime, and we hold `&mut self`.
        let frame_slice =
            unsafe { std::slice::from_raw_parts_mut(self.data.add(offset), self.frame_bytes) };

        let pixmap = PixmapMut::new(self.width, self.height, frame_slice)
            .expect("frame_slice length matches width * height * 4");
        self.ctx.render_with(
            pixmap,
            &mut self.resources,
            RasterizerSettings {
                render_mode: RenderMode::OptimizeSpeed,
                target_init: TargetInit::Clear(AlphaColor::<Srgb>::TRANSPARENT),
                pixel_format: PixelFormat::Rgba8,
                offset: (0, 0),
            },
        );
        rgba8_to_argb8888_in_place(frame_slice);
        self.index ^= 1;
        out
    }

    /// Copy the most recently rendered frame into the other buffer as well (used after
    /// initial draw if both buffers should start populated).
    pub(crate) fn copy_ready_to_back(&mut self) {
        let src_offset = self.ready_index() * self.frame_bytes;
        let dst_offset = self.index * self.frame_bytes;
        // SAFETY: both halves are disjoint slices inside the caller-guaranteed `2 * frame_bytes`.
        unsafe {
            std::ptr::copy_nonoverlapping(
                self.data.add(src_offset),
                self.data.add(dst_offset),
                self.frame_bytes,
            );
        }
    }

    /// Writes pending drawing to memory (already rasterized synchronously in `render`).
    pub fn flush(&self) {}

    /// The frame drawn last, ready to be shown: 0 or 1.
    pub fn ready_index(&self) -> usize {
        self.index ^ 1
    }
}

/// Convert premultiplied RGBA8 bytes in-place to Wayland `wl_shm::Format::Argb8888`
/// (native-endian `0xAARRGGBB`, i.e. `[B, G, R, A]` on little-endian hosts).
pub(crate) fn rgba8_to_argb8888_in_place(bytes: &mut [u8]) {
    #[cfg(target_endian = "little")]
    for px in bytes.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    #[cfg(target_endian = "big")]
    for px in bytes.as_chunks_mut::<4>().0 {
        px.rotate_right(1);
    }
}
