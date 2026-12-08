//! A double-buffered canvas over memory the caller owns: two ARGB32 frames side by side,
//! drawn in logical pixels.

// The workspace denies unsafe code; Cairo draws into the caller's memory through a raw pointer (DECISIONS.md).
#![allow(unsafe_code)]

use cairo::{Context, Format, ImageSurface};

use tofi_rs_gui_ui::{Error, Result};

#[cfg(test)]
mod tests;

/// Two frames to draw into in turn: while one is on screen, the next is drawn in the other.
pub struct Canvas {
    surfaces: [ImageSurface; 2],
    contexts: [Context; 2],
    /// Which frame is drawn into next.
    index: usize,
}

impl Canvas {
    /// A canvas over `data`: two frames of `width × height` physical pixels, one after the
    /// other, scaled by `scale_numerator / 120` so drawing uses logical pixels.
    ///
    /// # Errors
    ///
    /// When Cairo cannot create a surface or a context over the memory.
    ///
    /// # Safety
    ///
    /// `data` must point to at least `width × height × 4 × 2` bytes that stay valid,
    /// writable and not otherwise aliased for the canvas's whole life.
    pub unsafe fn new(
        data: *mut u8,
        width: u32,
        height: u32,
        scale_numerator: u32,
    ) -> Result<Self> {
        let scale = scale_numerator as f64 / 120.0;
        let stride = width as i32 * 4;
        let frame_bytes = (width * height * 4) as usize;
        let surface = |i: usize, ptr: *mut u8| {
            // SAFETY: the caller guarantees both frames are valid for the canvas's life.
            unsafe {
                ImageSurface::create_for_data_unsafe(
                    ptr,
                    Format::ARgb32,
                    width as i32,
                    height as i32,
                    stride,
                )
            }
            .map_err(|e| Error::Render(format!("entry surface[{i}]: {e}")))
        };
        let surface0 = surface(0, data)?;
        // SAFETY: the second frame starts right after the first, inside the caller's memory.
        let surface1 = surface(1, unsafe { data.add(frame_bytes) })?;
        surface0.set_device_scale(scale, scale);
        surface1.set_device_scale(scale, scale);
        let cr0 =
            Context::new(&surface0).map_err(|e| Error::Render(format!("entry context[0]: {e}")))?;
        let cr1 =
            Context::new(&surface1).map_err(|e| Error::Render(format!("entry context[1]: {e}")))?;
        Ok(Self {
            surfaces: [surface0, surface1],
            contexts: [cr0, cr1],
            index: 0,
        })
    }

    /// Both frames' contexts, for drawing what never changes.
    pub(crate) fn contexts(&self) -> &[Context; 2] {
        &self.contexts
    }

    /// The context of the frame drawn into next.
    pub(crate) fn context(&self) -> &Context {
        &self.contexts[self.index]
    }

    /// The other frame is drawn into next.
    pub(crate) fn flip(&mut self) {
        self.index ^= 1;
    }

    /// Writes pending drawing to the memory.
    pub fn flush(&self) {
        self.surfaces[0].flush();
        self.surfaces[1].flush();
    }

    /// The frame drawn last, ready to be shown: 0 or 1.
    pub fn ready_index(&self) -> usize {
        self.index ^ 1
    }
}
