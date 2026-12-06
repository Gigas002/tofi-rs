//! Fakes for the ports, for tests: a scripted platform and a recording painter.

use std::collections::VecDeque;

use tofi_rs_gui_ui::molecules::launcher::Frame;
use tofi_rs_wayland::Event;

use crate::error::RunError;
use crate::screens::launcher::view::Painter;
use crate::ui::Platform;

/// A key press with no modifiers: `key` is an evdev code, or `u32::MAX` with `ch`.
pub(crate) fn key(key: u32) -> Event {
    Event::Key {
        ctrl: false,
        alt: false,
        shift: false,
        key,
        ch: 0,
    }
}

/// `c` typed.
pub(crate) fn typed(c: char) -> Event {
    Event::Key {
        ctrl: false,
        alt: false,
        shift: false,
        key: u32::MAX,
        ch: c as u32,
    }
}

/// `key` with Control held.
pub(crate) fn ctrl(key: u32) -> Event {
    Event::Key {
        ctrl: true,
        alt: false,
        shift: false,
        key,
        ch: 0,
    }
}

/// A platform that hands out a script of event batches, one per wait.
#[derive(Default)]
pub(crate) struct ScriptedPlatform {
    /// The batches still to come; once they run out, the window is closed.
    pub(crate) script: VecDeque<Vec<Event>>,
    /// Waits so far.
    pub(crate) waits: usize,
    /// Frames shown.
    pub(crate) presents: usize,
    /// Pastes begun.
    pub(crate) pastes: usize,
    /// After this many waits, `wait` fails.
    pub(crate) fail_after: Option<usize>,
    /// The script ran out: the compositor closed the window.
    closed: bool,
}

impl ScriptedPlatform {
    /// A platform handing out `batches`, then closing the window.
    pub(crate) fn new(batches: Vec<Vec<Event>>) -> Self {
        Self {
            script: batches.into(),
            ..Self::default()
        }
    }
}

impl Platform for ScriptedPlatform {
    fn wait(&mut self) -> Result<Vec<Event>, RunError> {
        if self.fail_after == Some(self.waits) {
            return Err(RunError::Connection("scripted failure".to_owned()));
        }
        self.waits += 1;
        match self.script.pop_front() {
            Some(batch) => Ok(batch),
            None => {
                self.closed = true;
                Ok(Vec::new())
            }
        }
    }

    fn closed(&self) -> bool {
        self.closed
    }

    fn begin_paste(&mut self) {
        self.pastes += 1;
    }

    fn present(&mut self) -> Result<(), RunError> {
        self.presents += 1;
        Ok(())
    }
}

/// What a frame showed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Painted {
    /// The input.
    pub(crate) input: String,
    /// The results drawn.
    pub(crate) results: Vec<String>,
    /// The selection among them.
    pub(crate) selection: usize,
}

/// A painter that records each frame, and fits `fit` results.
pub(crate) struct FakePainter {
    /// How many results fit.
    pub(crate) fit: usize,
    /// The frames painted, oldest first.
    pub(crate) frames: Vec<Painted>,
}

impl FakePainter {
    /// A painter fitting `fit` results.
    pub(crate) fn fitting(fit: usize) -> Self {
        Self {
            fit,
            frames: Vec::new(),
        }
    }
}

impl Painter for FakePainter {
    fn paint(&mut self, frame: &Frame<'_>) -> usize {
        let shown: Vec<String> = frame
            .results
            .iter()
            .skip(frame.first_result)
            .take(self.fit)
            .cloned()
            .collect();
        let drawn = shown.len();
        self.frames.push(Painted {
            input: frame.input.to_owned(),
            results: shown,
            selection: frame.selection,
        });
        drawn
    }
}
