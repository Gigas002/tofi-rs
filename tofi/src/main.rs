//! `tofi`: a Wayland application launcher. The run itself is `app`'s.

mod app;
mod cli;
#[cfg(feature = "completions")]
mod completions;
mod config;
mod error;
#[cfg(feature = "history")]
#[allow(dead_code)]
mod history;
#[cfg(feature = "logging")]
mod logger;
#[cfg(feature = "wayland")]
mod screens;
mod settings;
#[cfg(all(test, feature = "wayland"))]
mod testing;
mod theme;
#[cfg(feature = "wayland")]
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    app::main()
}
