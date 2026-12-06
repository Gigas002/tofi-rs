//! Application entry point — Wayland wiring, event loop, and submission logic.

#[cfg(feature = "renderer")]
mod filter_utils;
mod history_utils;
#[cfg(feature = "wayland")]
mod launch;
mod run_utils;
mod submit_utils;

#[cfg(feature = "wayland")]
use crate::settings::LaunchMode;
use crate::settings::Settings;

/// What draws the launcher: the design system's, with the `renderer` feature.
#[cfg(all(feature = "wayland", feature = "renderer"))]
type Painter = tofi_rs_gui_ui::molecules::launcher::Launcher;
/// Nothing draws without the `renderer` feature.
#[cfg(all(feature = "wayland", not(feature = "renderer")))]
type Painter = ();

// ── Public entry point ────────────────────────────────────────────────────────

/// Run the Wayland event loop. Returns `true` on selection, `false` on cancel.
pub fn run(settings: Settings) -> bool {
    let result = run_inner(settings);
    libtofi_rs::noop();
    result
}

// ── Feature-gated top-level implementations ───────────────────────────────────

#[cfg(feature = "wayland")]
fn run_inner(settings: Settings) -> bool {
    tracing::debug!("connecting to Wayland");
    let (mut state, mut event_queue) =
        tofi_rs_wayland::connect().expect("Failed to initialize Wayland");
    tracing::debug!("Wayland connected");

    let mode = settings.mode;
    state.physical_keybindings = true;
    state.hide_cursor = settings.hide_cursor;
    state.keyboard_state.physical_keybindings = true;

    let selected_output = select_output(&state.outputs, &settings.target_output);
    let (out_w, out_h) = output_size(selected_output);
    let px_scale = pixel_scale(&settings, selected_output);
    tracing::debug!(width = out_w, height = out_h, px_scale, "output size");
    let surface_cfg =
        make_surface_config(&settings, out_w, out_h, px_scale, selected_output.cloned());
    tracing::debug!(
        width = surface_cfg.width,
        height = surface_cfg.height,
        "creating layer surface",
    );

    tofi_rs_wayland::surface::create_surface(&mut state, &mut event_queue, &surface_cfg, {
        let c = settings.background_color;
        [c.r, c.g, c.b, c.a]
    })
    .expect("Failed to create layer surface");

    let mut launch = launch::Launch::default();
    #[cfg(feature = "renderer")]
    let (all_entries, mut painter) = {
        let (width, height) = (surface_cfg.width, surface_cfg.height);
        init_entry(
            &mut state,
            &mut event_queue,
            &mut launch,
            &settings,
            (width, height),
            mode,
        )
    };
    #[cfg(not(feature = "renderer"))]
    let (all_entries, mut painter): (Vec<String>, Painter) = (Vec::new(), ());

    let _ = tofi_rs_wayland::Anchor::Top;
    event_loop(
        &mut state,
        &mut event_queue,
        &mut launch,
        &settings,
        mode,
        all_entries,
        &mut painter,
    )
}

#[cfg(not(feature = "wayland"))]
fn run_inner(settings: Settings) -> bool {
    let _ = settings;
    false
}

// ── Wayland event loop ────────────────────────────────────────────────────────

#[cfg(feature = "wayland")]
fn event_loop(
    state: &mut tofi_rs_wayland::WaylandState,
    event_queue: &mut tofi_rs_wayland::EventQueue<tofi_rs_wayland::WaylandState>,
    launch: &mut launch::Launch,
    settings: &Settings,
    mode: LaunchMode,
    all_entries: Vec<String>,
    painter: &mut Painter,
) -> bool {
    #[cfg(not(feature = "renderer"))]
    let _ = (all_entries, painter);
    // The query `entry.results` was last filtered for; it starts unfiltered.
    #[cfg(feature = "renderer")]
    let mut filtered_for = String::new();
    // drun entries' keywords, in the order of `all_entries`; empty otherwise.
    #[cfg(feature = "renderer")]
    let keywords: Vec<String> = launch
        .drun_entries
        .iter()
        .map(|e| e.keywords.clone())
        .collect();

    loop {
        event_queue.flush().expect("Wayland flush failed");

        let timeout_ms = compute_timeout(state);
        poll_events(state, event_queue, timeout_ms);
        apply_events(state, launch);

        #[cfg(feature = "clipboard")]
        if state.clipboard.read_fd.is_some() {
            tofi_rs_wayland::read_clipboard(state);
            apply_events(state, launch);
        }

        handle_key_repeat(state);
        apply_events(state, launch);

        if state.closed || launch.close {
            tracing::debug!("user cancelled");
            return false;
        }

        if launch.submit {
            launch.submit = false;
            tracing::debug!("user submitted");
            if let Some(result) = on_submit(launch, settings, mode) {
                return result;
            }
        }

        if launch.redraw {
            launch.redraw = false;
            #[cfg(feature = "renderer")]
            handle_redraw(
                state,
                event_queue,
                launch,
                painter,
                Filter {
                    all_entries: &all_entries,
                    keywords: &keywords,
                    filtered_for: &mut filtered_for,
                },
                settings,
            );
        }
    }
}

// ── Event loop helpers ────────────────────────────────────────────────────────

/// Applies the platform's queued events to the launcher, oldest first.
#[cfg(feature = "wayland")]
fn apply_events(state: &mut tofi_rs_wayland::WaylandState, launch: &mut launch::Launch) {
    for event in state.take_events() {
        if launch.apply(&event) == launch::Effect::Paste {
            #[cfg(feature = "clipboard")]
            state.clipboard.begin_paste();
            #[cfg(not(feature = "clipboard"))]
            tracing::debug!("Paste: clipboard feature disabled");
        }
    }
}

#[cfg(feature = "wayland")]
fn compute_timeout(state: &tofi_rs_wayland::WaylandState) -> i32 {
    match state.keyboard_state.repeat.timeout() {
        None => -1,
        Some(d) => d.as_millis().min(i32::MAX as u128) as i32,
    }
}

#[cfg(feature = "wayland")]
fn poll_events(
    state: &mut tofi_rs_wayland::WaylandState,
    event_queue: &mut tofi_rs_wayland::EventQueue<tofi_rs_wayland::WaylandState>,
    timeout_ms: i32,
) {
    let guard = event_queue.prepare_read();
    if let Some(ref g) = guard {
        use rustix::event::{PollFd, PollFlags, Timespec, poll};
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
        if let Some(cfd) = state.clipboard.read_fd.as_ref() {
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
    event_queue
        .dispatch_pending(state)
        .expect("Wayland dispatch error");
}

#[cfg(feature = "wayland")]
fn handle_key_repeat(state: &mut tofi_rs_wayland::WaylandState) {
    if state.keyboard_state.repeat.active && state.keyboard_state.repeat.rate > 0 {
        use std::time::Instant;
        if Instant::now() >= state.keyboard_state.repeat.next {
            let keycode = state.keyboard_state.repeat.keycode;
            state.keyboard_state.advance_repeat();
            tofi_rs_wayland::press(state, keycode);
        }
    }
}

#[cfg(all(feature = "wayland", feature = "renderer"))]
fn on_submit(launch: &launch::Launch, settings: &Settings, mode: LaunchMode) -> Option<bool> {
    if submit_utils::do_submit(launch, settings, mode) {
        Some(true)
    } else {
        None
    }
}

#[cfg(all(feature = "wayland", not(feature = "renderer")))]
fn on_submit(_launch: &launch::Launch, _settings: &Settings, _mode: LaunchMode) -> Option<bool> {
    Some(true)
}

/// Every entry, and the query the results were last filtered for.
#[cfg(all(feature = "wayland", feature = "renderer"))]
struct Filter<'a> {
    /// Every entry, unfiltered.
    all_entries: &'a [String],
    /// drun entries' keywords, in the order of `all_entries`; empty otherwise.
    keywords: &'a [String],
    /// The query `entry.results` was last filtered for.
    filtered_for: &'a mut String,
}

#[cfg(all(feature = "wayland", feature = "renderer"))]
fn handle_redraw(
    state: &mut tofi_rs_wayland::WaylandState,
    event_queue: &mut tofi_rs_wayland::EventQueue<tofi_rs_wayland::WaylandState>,
    launch: &mut launch::Launch,
    painter: &mut Painter,
    filter: Filter<'_>,
    settings: &Settings,
) {
    let Filter {
        all_entries,
        keywords,
        filtered_for,
    } = filter;
    if let Some(entry) = launch.entry.as_mut() {
        // Navigation redraws too; only a changed query needs a new list.
        if entry.input != *filtered_for {
            entry.results =
                filter_utils::filter(all_entries, keywords, &entry.input, settings.algorithm);
            filtered_for.clone_from(&entry.input);
            tracing::debug!(count = entry.results.len(), "results filtered");
        }
        entry.num_results_drawn = painter.draw(&frame(entry));
        painter.flush();
        tofi_rs_wayland::surface::draw(state).expect("Failed to redraw entry");
        event_queue.flush().expect("Wayland flush after redraw");
    }
}

// ── Renderer initialisation ───────────────────────────────────────────────────

#[cfg(all(feature = "wayland", feature = "renderer"))]
#[allow(unsafe_code)]
fn init_entry(
    state: &mut tofi_rs_wayland::WaylandState,
    event_queue: &mut tofi_rs_wayland::EventQueue<tofi_rs_wayland::WaylandState>,
    launch: &mut launch::Launch,
    settings: &Settings,
    (width, height): (u32, u32),
    mode: LaunchMode,
) -> (Vec<String>, Painter) {
    use libtofi_rs::entry::Entry;
    use tofi_rs_wayland::scale::scale_apply_inverse;

    let (data_ptr, phys_w, phys_h, buffer_scale) = {
        let surf = state.surface.as_mut().expect("surface must exist");
        let shm = surf.shm.as_mut().expect("SHM pool must exist");
        let ptr = shm.data_both_frames_ptr();
        (ptr, surf.phys_width, surf.phys_height, surf.scale)
    };
    // With `scale = false`, theme lengths are physical pixels: draw 1:1.
    let scale_num = if settings.scale { buffer_scale } else { 120 };
    let entry_config = if settings.scale {
        make_entry_config(settings, width, height)
    } else {
        make_entry_config(settings, phys_w, phys_h)
    };

    let mut entry = Entry {
        show_cursor: entry_config.cursor_theme.show,
        ..Entry::default()
    };
    let logical = (
        scale_apply_inverse(phys_w, scale_num),
        scale_apply_inverse(phys_h, scale_num),
    );
    // SAFETY: the SHM pool holds both frames and lives in `state` for the whole run,
    // longer than the painter; nothing else writes to it while the painter lives.
    let mut painter =
        unsafe { Painter::new(data_ptr, phys_w, phys_h, scale_num, logical, entry_config) }
            .expect("Failed to create entry");

    entry.results = load_mode_entries(mode, settings, launch);
    let all_entries = entry.results.clone();
    tracing::debug!(count = all_entries.len(), "entries loaded");
    entry.num_results_drawn = painter.draw(&frame(&entry));
    painter.flush();

    if let Some(surf) = state.surface.as_mut() {
        surf.index = painter.ready_index();
    }
    tofi_rs_wayland::surface::draw(state).expect("Failed to commit entry frame");
    event_queue.flush().expect("Wayland flush failed");
    launch.entry = Some(entry);
    tracing::debug!("entry widget initialized");

    (all_entries, painter)
}

/// What `entry` shows, for the painter.
#[cfg(all(feature = "wayland", feature = "renderer"))]
fn frame(entry: &libtofi_rs::entry::Entry) -> tofi_rs_gui_ui::molecules::launcher::Frame<'_> {
    tofi_rs_gui_ui::molecules::launcher::Frame {
        input: &entry.input,
        cursor_position: entry.cursor_position,
        results: &entry.results,
        first_result: entry.first_result,
        selection: entry.selection,
    }
}

// ── Private helpers ───────────────────────────────────────────────────────────

#[cfg(feature = "wayland")]
fn select_output<'a>(
    outputs: &'a [tofi_rs_wayland::OutputInfo],
    target: &str,
) -> Option<&'a tofi_rs_wayland::OutputInfo> {
    if target.is_empty() {
        return outputs.first();
    }
    match outputs.iter().find(|o| o.name == target) {
        found @ Some(_) => found,
        None => {
            tracing::warn!(
                target = %target,
                "requested output not found; letting compositor choose",
            );
            None
        }
    }
}

/// The logical size of `output`, which percentages and margins refer to.
#[cfg(feature = "wayland")]
fn output_size(output: Option<&tofi_rs_wayland::OutputInfo>) -> (u32, u32) {
    output
        .map(tofi_rs_wayland::OutputInfo::logical_size)
        .filter(|&(w, h)| w > 0 && h > 0)
        .unwrap_or((1920, 1080))
}

#[cfg(feature = "wayland")]
fn px(uv: &crate::theme::UnitValue, dim: u32) -> u32 {
    if uv.is_percent {
        uv.value * dim / 100
    } else {
        uv.value
    }
}

/// Physical pixels per logical pixel that the theme's pixel values must be
/// divided by to become logical: the output's scale with `scale = false`
/// (values are physical pixels), else 1.
#[cfg(feature = "wayland")]
fn pixel_scale(settings: &Settings, output: Option<&tofi_rs_wayland::OutputInfo>) -> f64 {
    if settings.scale {
        return 1.0;
    }
    output
        .map(|o| (o.physical_size(), o.logical_size()))
        .filter(|&(_, (lw, _))| lw > 0)
        .map(|((pw, _), (lw, _))| pw as f64 / lw as f64)
        .unwrap_or(1.0)
}

/// Like [`px`], but a pixel value is divided by `px_scale` (see [`pixel_scale`]);
/// a percentage of a logical `dim` is already logical.
#[cfg(feature = "wayland")]
fn logical_px(uv: &crate::theme::UnitValue, dim: u32, px_scale: f64) -> u32 {
    if uv.is_percent {
        px(uv, dim)
    } else {
        (uv.value as f64 / px_scale).round() as u32
    }
}

#[cfg(feature = "wayland")]
fn make_surface_config(
    settings: &Settings,
    out_w: u32,
    out_h: u32,
    px_scale: f64,
    output: Option<tofi_rs_wayland::OutputInfo>,
) -> tofi_rs_wayland::surface::SurfaceConfig {
    use submit_utils::anchor_to_layer;
    let l = |uv, dim| logical_px(uv, dim, px_scale);
    tofi_rs_wayland::surface::SurfaceConfig {
        width: l(&settings.width, out_w),
        height: l(&settings.height, out_h),
        anchor: anchor_to_layer(settings.anchor),
        exclusive_zone: -1,
        margin_top: l(&settings.margin_top, out_h) as i32,
        margin_right: l(&settings.margin_right, out_w) as i32,
        margin_bottom: l(&settings.margin_bottom, out_h) as i32,
        margin_left: l(&settings.margin_left, out_w) as i32,
        output,
    }
}

#[cfg(all(feature = "wayland", feature = "renderer"))]
fn make_entry_config(
    settings: &Settings,
    width: u32,
    height: u32,
) -> tofi_rs_gui_ui::tokens::look::Look {
    use submit_utils::{cursor_to_entry, text_style_to_entry};
    tofi_rs_gui_ui::tokens::look::Look {
        font_name: settings.font.clone(),
        font_size: settings.font_size,
        font_features: settings.font_features.clone(),
        font_variations: settings.font_variations.clone(),
        hint_font: settings.hint_font,
        foreground_color: settings.foreground_color,
        background_color: settings.background_color,
        border_color: settings.border_color,
        outline_color: settings.outline_color,
        selection_highlight_color: settings.selection_highlight_color,
        corner_radius: settings.corner_radius,
        border_width: settings.border_width,
        outline_width: settings.outline_width,
        padding_top: px(&settings.padding_top, height),
        padding_bottom: px(&settings.padding_bottom, height),
        padding_left: px(&settings.padding_left, width),
        padding_right: px(&settings.padding_right, width),
        clip_to_padding: settings.clip_to_padding,
        prompt_text: settings.prompt_text.clone(),
        prompt_padding: settings.prompt_padding,
        placeholder_text: String::new(),
        num_results: settings.num_results,
        result_spacing: settings.result_spacing as i32,
        horizontal: settings.horizontal,
        input_width: 0,
        hide_input: settings.hide_input,
        hidden_character: settings.hidden_character.to_string(),
        prompt_theme: text_style_to_entry(&settings.prompt_style),
        input_theme: text_style_to_entry(&settings.input_style),
        placeholder_theme: text_style_to_entry(&crate::theme::TextStyle::default()),
        default_result_theme: text_style_to_entry(&settings.default_result_style),
        alternate_result_theme: text_style_to_entry(&settings.alternate_result_style),
        selection_theme: text_style_to_entry(&settings.selection_style),
        cursor_theme: cursor_to_entry(&settings.cursor),
    }
}

#[cfg(all(feature = "wayland", feature = "renderer"))]
fn load_mode_entries(
    mode: LaunchMode,
    settings: &Settings,
    launch: &mut launch::Launch,
) -> Vec<String> {
    match mode {
        LaunchMode::Dmenu => {
            let mut items = libtofi_rs::dmenu::read_lines(!settings.ascii_input);
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) =
                    history_utils::history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                history_utils::sort_by_history(&mut items, &hist);
            }
            items
        }
        LaunchMode::Run => {
            let mut commands = run_utils::run_commands_cached();
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) =
                    history_utils::history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                history_utils::sort_by_history(&mut commands, &hist);
            }
            commands
        }
        LaunchMode::Drun => {
            let dirs = libtofi_rs::drun::application_dirs();
            // Without a cache directory, don't cache: a fixed path in /tmp
            // could be planted by another user, and the cache holds commands.
            let mut entries = match libtofi_rs::drun::default_cache_path() {
                Some(cache_path) => {
                    libtofi_rs::drun::entries_cached(&dirs, &cache_path).unwrap_or_default()
                }
                None => libtofi_rs::drun::scan(&dirs),
            };
            #[cfg(feature = "history")]
            if settings.use_history
                && let Some(hp) =
                    history_utils::history_path(mode, settings.history_file.as_deref())
                && let Ok(hist) = crate::history::load(&hp)
            {
                history_utils::sort_drun_by_history(&mut entries, &hist);
            }
            let names: Vec<String> = entries.iter().map(|e| e.name.clone()).collect();
            launch.drun_entries = entries;
            names
        }
    }
}

#[cfg(test)]
mod tests;
