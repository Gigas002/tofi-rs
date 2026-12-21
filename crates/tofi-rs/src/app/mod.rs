//! The run: the command line, the config and the theme resolved into settings, the
//! single-instance lock, then the window, the entries for the mode and the launcher's
//! loop, and finally what was chosen carried out.

#[cfg(feature = "wayland")]
mod entries;
#[cfg(feature = "wayland")]
mod look;
#[cfg(feature = "wayland")]
mod painter;
#[cfg(feature = "wayland")]
mod platform;
#[cfg(feature = "wayland")]
mod submit;

use std::process::ExitCode;

use clap::Parser as _;

use crate::error::RunError;
use crate::settings::Settings;

/// tofi, from the command line to the exit code: 0 when something was chosen, 1 when
/// cancelled or on an error, which is printed.
pub fn main() -> ExitCode {
    let cli = crate::cli::Cli::parse();

    // Load config early so [logging].level is available before subscriber init;
    // its problems are logged once logging is up. A missing default config is
    // fine, a missing `--config` is not.
    let config_path = cli.config.clone().or_else(crate::config::default_path);
    let (config, config_problems) = config_path
        .as_deref()
        .filter(|p| cli.config.is_some() || p.exists())
        .map(crate::config::load)
        .unwrap_or_default();

    #[cfg(feature = "logging")]
    crate::logger::init(
        cli.log_level
            .as_deref()
            .or(config.logging.level.as_deref())
            .unwrap_or("warn"),
    );

    tracing::debug!("tofi starting");
    for problem in &config_problems {
        problem.log();
    }

    #[cfg(feature = "completions")]
    if let Some(shell) = cli.completions {
        crate::completions::generate_completions(shell);
        return ExitCode::SUCCESS;
    }

    // Only one launcher at a time; printing completions doesn't count.
    let _lock = match tofi_rs_core::lock::try_acquire_default() {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            tracing::warn!("Another tofi instance is already running");
            return ExitCode::FAILURE;
        }
        Err(e) => return fail(&RunError::Lock(e)),
    };

    tracing::debug!(
        path = ?config_path,
        "config loaded",
    );

    // Resolve and load theme.
    let theme_path = cli.theme.clone().map(|p| p.to_path_buf()).or_else(|| {
        config.base.theme.as_deref().and_then(|name| {
            let config_dir = config_path.as_deref().and_then(|p| p.parent());
            crate::theme::resolve_path(name, config_dir)
        })
    });
    let (theme, theme_problems) = theme_path
        .as_deref()
        .map(crate::theme::load)
        .unwrap_or_default();
    for problem in &theme_problems {
        problem.log();
    }

    tracing::debug!(
        path = ?theme_path,
        "theme loaded",
    );

    let settings = crate::settings::build(&cli, &config, &theme);

    tracing::info!(
        mode = ?settings.mode,
        output = %settings.target_output,
        algorithm = ?settings.algorithm,
        "settings resolved",
    );

    match run(settings) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => fail(&e),
    }
}

/// Prints `error` and fails.
fn fail(error: &RunError) -> ExitCode {
    eprintln!("tofi: {error}");
    ExitCode::FAILURE
}

/// Shows the launcher until the user chooses (`true`) or cancels (`false`).
#[cfg(feature = "wayland")]
#[allow(unsafe_code)]
fn run(settings: Settings) -> Result<bool, RunError> {
    use tofi_rs_wayland::scale::scale_apply_inverse;

    use crate::screens::launcher::{LauncherScreen, Options, view};
    use crate::settings::LaunchMode;

    let renderer = painter::resolve_renderer(settings.renderer)?;
    tracing::info!(renderer = renderer.as_str(), "selected renderer");

    tracing::debug!("connecting to Wayland");
    let (state, queue) = tofi_rs_wayland::connect().map_err(RunError::Connect)?;
    tracing::debug!("Wayland connected");
    // Declared before the painter, which draws into its buffers, so it is dropped after.
    let mut platform = platform::WaylandPlatform { state, queue };
    let (state, queue) = (&mut platform.state, &mut platform.queue);

    let mode = settings.mode;
    state.physical_keybindings = true;
    state.hide_cursor = settings.hide_cursor;
    state.keyboard_state.physical_keybindings = true;

    let selected_output = look::select_output(&state.outputs, &settings.target_output);
    let (out_w, out_h) = look::output_size(selected_output);
    let px_scale = look::pixel_scale(&settings, selected_output);
    tracing::debug!(width = out_w, height = out_h, px_scale, "output size");
    let surface_cfg =
        look::make_surface_config(&settings, out_w, out_h, px_scale, selected_output.cloned());
    tracing::debug!(
        width = surface_cfg.width,
        height = surface_cfg.height,
        "creating layer surface",
    );

    let background = settings.background_color;
    tofi_rs_wayland::surface::create_surface(
        state,
        queue,
        &surface_cfg,
        [background.r, background.g, background.b, background.a],
    )
    .map_err(RunError::Window)?;

    let no_surface = || RunError::Window(tofi_rs_wayland::Error::Wayland("no surface".into()));
    let (data_ptr, phys_w, phys_h, buffer_scale) = {
        let surf = state.surface.as_mut().ok_or_else(no_surface)?;
        let shm = surf.shm.as_mut().ok_or_else(no_surface)?;
        let ptr = shm.data_both_frames_ptr();
        (ptr, surf.phys_width, surf.phys_height, surf.scale)
    };
    // With `scale = false`, theme lengths are physical pixels: draw 1:1.
    let scale_num = if settings.scale { buffer_scale } else { 120 };
    let look = if settings.scale {
        look::make_entry_config(&settings, surface_cfg.width, surface_cfg.height)
    } else {
        look::make_entry_config(&settings, phys_w, phys_h)
    };
    let options = Options {
        drun: matches!(mode, LaunchMode::Drun),
        require_match: settings.require_match,
        algorithm: settings.algorithm,
        auto_accept_single: false,
        show_cursor: look.cursor_theme.show,
    };
    let logical = (
        scale_apply_inverse(phys_w, scale_num),
        scale_apply_inverse(phys_h, scale_num),
    );
    // SAFETY: the SHM pool holds both frames and lives in `platform` for the whole run,
    // longer than the painter; nothing else writes to it while the painter lives.
    let mut painter = unsafe {
        painter::ActivePainter::new(renderer, data_ptr, phys_w, phys_h, scale_num, logical, look)
    }?;

    let (all, drun_entries) = entries::load(mode, &settings);
    tracing::debug!(count = all.len(), "entries loaded");
    let mut screen = LauncherScreen::new(all, drun_entries, options);
    view::draw(&mut screen, &mut painter);

    if let Some(surf) = state.surface.as_mut() {
        surf.index = painter.ready_index();
    }
    tofi_rs_wayland::surface::draw(state).map_err(RunError::Window)?;
    queue
        .flush()
        .map_err(|e| RunError::Connection(e.to_string()))?;
    tracing::debug!("entry widget initialized");

    match crate::ui::run(&mut screen, &mut platform, &mut painter)? {
        Some(choice) => {
            submit::carry_out(choice, &settings, mode);
            Ok(true)
        }
        None => Ok(false),
    }
}

/// Without Wayland there is no launcher: nothing is chosen.
#[cfg(not(feature = "wayland"))]
fn run(settings: Settings) -> Result<bool, RunError> {
    let _ = settings;
    Ok(false)
}
