//! Wayland clipboard / paste (`wl_data_device`). Feature **`clipboard`** (implies **`wayland`**).
//!
//! Tracks the current `wl_data_offer` announced by the compositor, negotiates
//! a plain-text MIME type, and provides [`ClipboardState::begin_paste`] to
//! open a pipe and request the compositor write clipboard data into it.

use rustix::pipe::{PipeFlags, pipe_with};
use std::os::fd::OwnedFd;
use wayland_client::protocol::wl_data_offer;

/// Preferred MIME type — UTF-8 plain text.
pub const MIME_TEXT_UTF8: &str = "text/plain;charset=utf-8";

/// Fallback MIME type — accepted when the UTF-8 variant is not offered.
pub const MIME_TEXT_PLAIN: &str = "text/plain";

/// Clipboard paste state — tracks the current `wl_data_offer` and the
/// read end of the pipe used to receive clipboard data from the compositor.
#[derive(Default)]
pub struct ClipboardState {
    /// The current selection's data offer; `None` when no selection is active.
    /// sctk destroys it when the compositor replaces the selection.
    pub offer: Option<wl_data_offer::WlDataOffer>,
    /// Negotiated MIME type for the current offer.
    pub mime_type: Option<String>,
    /// Read end of the pipe used to receive clipboard data.
    /// `None` when no paste is in progress; dropping closes the fd.
    pub read_fd: Option<OwnedFd>,
    /// The start of a character split across reads of the paste pipe.
    pending: Vec<u8>,
}

impl ClipboardState {
    /// Destroy the current offer and close any open clipboard pipe.
    ///
    /// Called when a new `wl_data_offer` arrives (replacing the previous one)
    /// or when the compositor clears the selection.
    pub fn reset(&mut self) {
        self.offer = None;
        // Dropping OwnedFd closes the file descriptor.
        self.read_fd = None;
        self.mime_type = None;
        self.pending.clear();
    }

    /// Close the clipboard pipe after paste is complete or on error.
    pub fn finish_paste(&mut self) {
        self.read_fd = None;
        self.pending.clear();
    }

    /// Decode a chunk read from the paste pipe; see [`decode_chunk`].
    pub fn decode(&mut self, chunk: &[u8]) -> String {
        decode_chunk(&mut self.pending, chunk)
    }

    /// Start a paste: open a non-blocking pipe, ask the compositor to write
    /// clipboard data to the write end, and store the read end for the main
    /// loop to drain.
    ///
    /// Returns `true` when a paste was successfully started (an offer with a
    /// known MIME type is available), `false` otherwise (nothing queued).
    pub fn begin_paste(&mut self) -> bool {
        if self.offer.is_none() || self.mime_type.is_none() {
            return false;
        }
        let mime_type = self.mime_type.clone().expect("checked above");

        let (read_fd, write_fd): (OwnedFd, OwnedFd) =
            match pipe_with(PipeFlags::CLOEXEC | PipeFlags::NONBLOCK) {
                Ok(fds) => fds,
                Err(e) => {
                    tracing::error!("Failed to open pipe for clipboard: {e}");
                    return false;
                }
            };

        // Give the write end to the compositor; it will write clipboard data
        // to it and then close it, giving us EOF on the read end.
        use std::os::fd::AsFd as _;
        if let Some(offer) = self.offer.as_ref() {
            offer.receive(mime_type, write_fd.as_fd());
        }
        // Close the write end — the compositor holds its own copy.
        drop(write_fd);

        self.read_fd = Some(read_fd);
        tracing::debug!("Clipboard paste started");
        true
    }
}

/// The text MIME type to paste from an offer of `types`: UTF-8 plain text, else plain
/// text, else none.
pub fn pick_mime_type(types: &[String]) -> Option<String> {
    [MIME_TEXT_UTF8, MIME_TEXT_PLAIN]
        .into_iter()
        .find(|wanted| types.iter().any(|t| t == wanted))
        .map(str::to_owned)
}

/// Decode `chunk`, following the bytes left in `pending` by the previous
/// chunk, as UTF-8.
///
/// Reads can split a character; its first bytes stay in `pending` for the
/// next call. Invalid bytes are dropped.
pub fn decode_chunk(pending: &mut Vec<u8>, chunk: &[u8]) -> String {
    pending.extend_from_slice(chunk);
    let mut text = String::new();
    let mut rest: &[u8] = pending;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                text.push_str(valid);
                rest = &[];
                break;
            }
            Err(e) => {
                let (valid, after) = rest.split_at(e.valid_up_to());
                // The first `valid_up_to` bytes are valid UTF-8.
                text.push_str(std::str::from_utf8(valid).unwrap_or_default());
                match e.error_len() {
                    // Invalid bytes: drop them and go on.
                    Some(len) => rest = &after[len..],
                    // An incomplete character at the end: keep it.
                    None => {
                        rest = after;
                        break;
                    }
                }
            }
        }
    }
    let keep = rest.len();
    pending.drain(..pending.len() - keep);
    text
}
