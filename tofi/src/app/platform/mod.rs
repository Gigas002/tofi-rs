//! The real [`Platform`]: the Wayland connection, polled with the clipboard's pipe and
//! the key-repeat timer.

use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use tofi_rs_wayland::{Event, EventQueue, WaylandState};

use crate::error::RunError;
use crate::ui::Platform;

/// The connection and its queue.
pub(crate) struct WaylandPlatform {
    /// The connection's state: globals, outputs, the surface, the keyboard.
    pub(crate) state: WaylandState,
    /// Its event queue.
    pub(crate) queue: EventQueue<WaylandState>,
}

impl Platform for WaylandPlatform {
    fn wait(&mut self) -> Result<Vec<Event>, RunError> {
        self.queue
            .flush()
            .map_err(|e| RunError::Connection(e.to_string()))?;
        let timeout_ms = compute_timeout(&self.state);
        self.poll_events(timeout_ms)?;

        #[cfg(feature = "clipboard")]
        if self.state.clipboard.read_fd.is_some() {
            tofi_rs_wayland::read_clipboard(&mut self.state);
        }

        handle_key_repeat(&mut self.state);
        Ok(self.state.take_events())
    }

    fn closed(&self) -> bool {
        self.state.closed
    }

    fn begin_paste(&mut self) {
        #[cfg(feature = "clipboard")]
        self.state.clipboard.begin_paste();
        #[cfg(not(feature = "clipboard"))]
        tracing::debug!("Paste: clipboard feature disabled");
    }

    fn present(&mut self) -> Result<(), RunError> {
        tofi_rs_wayland::surface::draw(&mut self.state).map_err(RunError::Window)?;
        self.queue
            .flush()
            .map_err(|e| RunError::Connection(e.to_string()))
    }
}

impl WaylandPlatform {
    /// Waits up to `timeout_ms` (forever when negative) for the connection or the
    /// clipboard's pipe, then dispatches what arrived.
    fn poll_events(&mut self, timeout_ms: i32) -> Result<(), RunError> {
        let guard = self.queue.prepare_read();
        if let Some(ref g) = guard {
            let wayland_fd = g.connection_fd();
            let ts;
            let timeout: Option<&Timespec> = if timeout_ms < 0 {
                None
            } else {
                let ms = timeout_ms as i64;
                ts = Timespec {
                    tv_sec: ms / 1000,
                    tv_nsec: (ms % 1000) * 1_000_000,
                };
                Some(&ts)
            };
            #[cfg(feature = "clipboard")]
            if let Some(cfd) = self.state.clipboard.read_fd.as_ref() {
                let mut pfds = [
                    PollFd::new(&wayland_fd, PollFlags::IN),
                    PollFd::new(cfd, PollFlags::IN),
                ];
                let _ = poll(&mut pfds, timeout);
            } else {
                let mut pfds = [PollFd::new(&wayland_fd, PollFlags::IN)];
                let _ = poll(&mut pfds, timeout);
            }
            #[cfg(not(feature = "clipboard"))]
            {
                let mut pfds = [PollFd::new(&wayland_fd, PollFlags::IN)];
                let _ = poll(&mut pfds, timeout);
            }
        }
        if let Some(g) = guard {
            let _ = g.read();
        }
        self.queue
            .dispatch_pending(&mut self.state)
            .map(drop)
            .map_err(|e| RunError::Connection(e.to_string()))
    }
}

/// Milliseconds until the held key repeats, or -1 to wait for the connection only.
fn compute_timeout(state: &WaylandState) -> i32 {
    match state.keyboard_state.repeat.timeout() {
        None => -1,
        Some(d) => d.as_millis().min(i32::MAX as u128) as i32,
    }
}

/// Presses the held key again when its repeat is due.
fn handle_key_repeat(state: &mut WaylandState) {
    if state.keyboard_state.repeat.active
        && state.keyboard_state.repeat.rate > 0
        && Instant::now() >= state.keyboard_state.repeat.next
    {
        let keycode = state.keyboard_state.repeat.keycode;
        state.keyboard_state.advance_repeat();
        tofi_rs_wayland::press(state, keycode);
    }
}
