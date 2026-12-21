//! Double-buffered SHM pool for a Wayland surface.
//!
//! # Design
//!
//! A single sctk [`RawPool`] of `2 × stride × height` bytes backs two
//! [`wl_buffer`] proxies at offsets 0 and `stride × height`.  The caller
//! writes pixels into [`ShmPool::data_mut`], then passes the matching
//! [`ShmPool::buffer`] to `wl_surface_attach`.
//!
//! sctk creates, maps and unmaps the shared memory; the pool and both buffers are
//! destroyed when the [`ShmPool`] is dropped.

use smithay_client_toolkit::shm::{Shm, raw::RawPool};
use wayland_client::{
    Dispatch, QueueHandle,
    protocol::{wl_buffer, wl_shm},
};

use crate::{Error, Result};

// ── ShmPool ───────────────────────────────────────────────────────────────────

/// Double-buffered SHM pool.
///
/// Holds `2 × stride × height` bytes of shared memory and exposes two
/// [`wl_buffer`] proxies at offsets 0 and `stride × height`.
pub struct ShmPool {
    /// The shared memory and its `wl_shm_pool`; both frames, contiguous.
    pool: RawPool,
    /// Bytes per row (`width * 4`).
    stride: usize,
    /// Bytes for one frame (`stride * height`).
    frame_size: usize,
    /// Two buffers at offsets 0 and `frame_size`.
    buffers: [wl_buffer::WlBuffer; 2],
}

impl ShmPool {
    /// Allocate a new double-buffered SHM pool for a surface of `width × height`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Wayland`] if the shared memory cannot be created or mapped.
    pub fn new<D>(shm: &Shm, qh: &QueueHandle<D>, width: u32, height: u32) -> Result<Self>
    where
        D: Dispatch<wl_buffer::WlBuffer, ()> + 'static,
    {
        let stride = width as usize * 4; // ARGB8888: 4 bytes/pixel
        let frame_size = stride * height as usize;
        let pool_size = frame_size * 2; // double-buffered

        let mut pool = RawPool::new(pool_size, shm)
            .map_err(|e| Error::Wayland(format!("wl_shm pool: {e}")))?;
        let mut buffer = |offset: usize| {
            pool.create_buffer(
                offset as i32,
                width as i32,
                height as i32,
                stride as i32,
                wl_shm::Format::Argb8888,
                (),
                qh,
            )
        };
        let buffers = [buffer(0), buffer(frame_size)];

        tracing::debug!(
            "SHM pool: {} KiB ({width}×{height} ×2 frames)",
            pool_size / 1024
        );

        Ok(Self {
            pool,
            stride,
            frame_size,
            buffers,
        })
    }

    /// Mutable byte slice for frame `index` (0 or 1).
    ///
    /// The slice covers exactly one frame (`stride × height` bytes, ARGB8888).
    pub fn data_mut(&mut self, index: usize) -> &mut [u8] {
        debug_assert!(index < 2, "buffer index must be 0 or 1");
        let offset = self.frame_size * index;
        &mut self.pool.mmap()[offset..offset + self.frame_size]
    }

    /// Reference to the [`wl_buffer`] for frame `index` (0 or 1).
    pub fn buffer(&self, index: usize) -> &wl_buffer::WlBuffer {
        &self.buffers[index]
    }

    /// Bytes per row.
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// Raw pointer to the start of the entire pool (both frames contiguous).
    ///
    /// The design system's canvas creates two Cairo surfaces
    /// from consecutive halves of this mapping.
    ///
    /// The pointer is valid for `2 × stride × height` bytes as long as this
    /// `ShmPool` is alive (the pool is never resized). The caller must not outlive `self`.
    pub fn data_both_frames_ptr(&mut self) -> *mut u8 {
        self.pool.mmap().as_mut_ptr()
    }
}

impl Drop for ShmPool {
    fn drop(&mut self) {
        for buffer in &self.buffers {
            buffer.destroy();
        }
    }
}
