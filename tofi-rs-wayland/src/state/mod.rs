//! The connection: globals, outputs, the seat's keyboard and pointer, the clipboard, and
//! what the compositor says, kept in [`WaylandState`].
//!
//! - [`connect`] establishes a connection and binds all registry globals.
//! - Key presses and pasted text are queued as [`Event`]s for the frontend.

use wayland_client::{
    Connection, Dispatch, QueueHandle,
    protocol::{
        wl_buffer, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_registry, wl_seat, wl_shm,
        wl_shm_pool, wl_surface,
    },
};

#[cfg(feature = "clipboard")]
use wayland_client::protocol::{wl_data_device, wl_data_device_manager, wl_data_offer};
use wayland_protocols::wp::{
    fractional_scale::v1::client::{wp_fractional_scale_manager_v1, wp_fractional_scale_v1},
    viewporter::client::{wp_viewport, wp_viewporter},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{zxdg_output_manager_v1, zxdg_output_v1};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};

#[cfg(feature = "clipboard")]
use crate::clipboard;
use crate::output::OutputInfo;
use crate::surface;
use crate::{Error, Result};

/// Re-export of the layer-surface anchor bitflag type so callers do not need a
/// direct `wayland-protocols-wlr` dependency.
pub use zwlr_layer_surface_v1::Anchor;

/// Re-export of the output transform enum so callers do not need a direct
/// `wayland-client` dependency.
pub use wl_output::Transform as OutputTransform;

/// Re-export of [`wayland_client::EventQueue`] so callers do not need a direct
/// `wayland-client` dependency.
pub use wayland_client::EventQueue;

// ── WaylandState ─────────────────────────────────────────────────────────────

/// Bound Wayland globals, the live connection, the surface, and the queued events.
///
/// Created by [`connect`]; drop to disconnect cleanly.  The [`EventQueue`]
/// returned alongside must be dispatched to keep the connection alive.
pub struct WaylandState {
    /// Raw connection; held to keep the backend alive for the session.
    pub connection: Connection,
    /// `wl_compositor` — required for surface creation.
    pub compositor: Option<wl_compositor::WlCompositor>,
    /// `wl_shm` — required for SHM buffer allocation.
    pub shm: Option<wl_shm::WlShm>,
    /// `wl_seat` — required for keyboard/pointer input.
    pub seat: Option<wl_seat::WlSeat>,
    /// `zwlr_layer_shell_v1` — required for the launcher layer surface.
    pub layer_shell: Option<zwlr_layer_shell_v1::ZwlrLayerShellV1>,
    /// `wp_viewporter` — optional; used for fractional HiDPI.
    pub viewporter: Option<wp_viewporter::WpViewporter>,
    /// `wp_fractional_scale_manager_v1` — optional; HiDPI support.
    pub fractional_scale_manager:
        Option<wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1>,
    /// All advertised outputs; names/modes populated after the second roundtrip.
    pub outputs: Vec<OutputInfo>,
    /// `zxdg_output_manager_v1` — optional; gives outputs' logical sizes.
    xdg_output_manager: Option<zxdg_output_manager_v1::ZxdgOutputManagerV1>,

    /// `wl_keyboard` obtained from `wl_seat` capabilities.
    pub keyboard: Option<wl_keyboard::WlKeyboard>,

    /// `wl_data_device_manager` — bound from registry; required for clipboard.
    #[cfg(feature = "clipboard")]
    pub data_device_manager: Option<wl_data_device_manager::WlDataDeviceManager>,
    /// `wl_data_device` — created from the manager; delivers selection events.
    #[cfg(feature = "clipboard")]
    pub data_device: Option<wl_data_device::WlDataDevice>,
    /// Clipboard paste state — current offer and active paste pipe.
    #[cfg(feature = "clipboard")]
    pub clipboard: clipboard::ClipboardState,

    /// `wl_pointer` obtained from `wl_seat` capabilities.
    pub pointer: Option<wl_pointer::WlPointer>,
    /// When `true`, the pointer cursor is hidden on `wl_pointer::enter`.
    pub hide_cursor: bool,
    /// XKB keymap, modifier state, and key-repeat tracking.
    pub keyboard_state: crate::keyboard::KeyboardState,

    /// Key presses and pasted text since the frontend last took them ([`Self::take_events`]).
    pub events: Vec<Event>,

    /// See `TofiConfig::physical_keybindings`.  Default: `true`.
    pub physical_keybindings: bool,

    /// The launcher's layer surface; populated by [`surface::create_surface`].
    pub surface: Option<surface::SurfaceState>,
    /// Set to `true` when the compositor sends `zwlr_layer_surface_v1::closed`.
    pub closed: bool,
    /// Preferred fractional scale from `wp_fractional_scale_v1` (denominator 120).
    ///
    /// `0` means not yet received; the caller should fall back to
    /// `integer_scale * 120` in that case.
    pub fractional_scale: u32,
}

impl WaylandState {
    /// The events queued since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    fn new(connection: Connection) -> Self {
        Self {
            connection,
            compositor: None,
            shm: None,
            seat: None,
            layer_shell: None,
            viewporter: None,
            fractional_scale_manager: None,
            outputs: Vec::new(),
            xdg_output_manager: None,
            #[cfg(feature = "clipboard")]
            data_device_manager: None,
            #[cfg(feature = "clipboard")]
            data_device: None,
            #[cfg(feature = "clipboard")]
            clipboard: clipboard::ClipboardState::default(),
            keyboard: None,
            keyboard_state: crate::keyboard::KeyboardState::new(true),
            pointer: None,
            hide_cursor: false,
            events: Vec::new(),
            physical_keybindings: true,
            surface: None,
            closed: false,
            fractional_scale: 0,
        }
    }
}

// ── Dispatch implementations ──────────────────────────────────────────────────

impl Dispatch<wl_registry::WlRegistry, ()> for WaylandState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        else {
            return;
        };
        match interface.as_str() {
            "wl_compositor" => {
                let v = version.min(4);
                state.compositor = Some(registry.bind(name, v, qh, ()));
                tracing::debug!("Bound wl_compositor v{v}");
            }
            "wl_shm" => {
                state.shm = Some(registry.bind(name, 1, qh, ()));
                tracing::debug!("Bound wl_shm v1");
            }
            "wl_seat" => {
                let v = version.min(7);
                state.seat = Some(registry.bind(name, v, qh, ()));
                tracing::debug!("Bound wl_seat v{v}");
            }
            "wl_output" => {
                if version < 4 {
                    tracing::warn!(
                        "Compositor advertises wl_output v{version} < 4; \
                         output name selection will not work"
                    );
                }
                let v = version.min(4);
                let idx = state.outputs.len();
                let output: wl_output::WlOutput = registry.bind(name, v, qh, idx);
                state.outputs.push(OutputInfo::new(output));
                tracing::debug!("Bound wl_output {name} v{v}");
            }
            "zwlr_layer_shell_v1" => {
                if version < 3 {
                    tracing::warn!(
                        "Compositor advertises zwlr_layer_shell_v1 v{version} < 3; \
                         screen anchoring may not work"
                    );
                }
                let v = version.min(3);
                state.layer_shell = Some(registry.bind(name, v, qh, ()));
                tracing::debug!("Bound zwlr_layer_shell_v1 v{v}");
            }
            "wp_viewporter" => {
                state.viewporter = Some(registry.bind(name, 1, qh, ()));
                tracing::debug!("Bound wp_viewporter v1");
            }
            "zxdg_output_manager_v1" => {
                let v = version.min(3);
                state.xdg_output_manager = Some(registry.bind(name, v, qh, ()));
                tracing::debug!("Bound zxdg_output_manager_v1 v{v}");
            }
            "wp_fractional_scale_manager_v1" => {
                state.fractional_scale_manager = Some(registry.bind(name, 1, qh, ()));
                tracing::debug!("Bound wp_fractional_scale_manager_v1 v1");
            }
            #[cfg(feature = "clipboard")]
            "wl_data_device_manager" => {
                let v = version.min(3);
                state.data_device_manager = Some(registry.bind(name, v, qh, ()));
                tracing::debug!("Bound wl_data_device_manager v{v}");
            }
            _ => {}
        }
    }
}

// `wl_compositor` has no events; impl required but never called.
impl Dispatch<wl_compositor::WlCompositor, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_compositor::WlCompositor,
        _event: wl_compositor::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_shm::WlShm,
        _event: wl_shm::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Seat capabilities — obtain `wl_keyboard` and/or `wl_pointer` as advertised.
impl Dispatch<wl_seat::WlSeat, ()> for WaylandState {
    fn event(
        state: &mut Self,
        seat: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        let wl_seat::Event::Capabilities {
            capabilities: wayland_client::WEnum::Value(caps),
        } = event
        else {
            return;
        };

        // ── Keyboard ──────────────────────────────────────────────────────────
        let have_keyboard = caps.contains(wl_seat::Capability::Keyboard);
        if have_keyboard && state.keyboard.is_none() {
            let kb = seat.get_keyboard(qh, ());
            tracing::debug!("Got keyboard from seat");
            state.keyboard = Some(kb);
        } else if !have_keyboard && let Some(kb) = state.keyboard.take() {
            kb.release();
            tracing::debug!("Released keyboard");
        }

        // ── Pointer ───────────────────────────────────────────────────────────
        let have_pointer = caps.contains(wl_seat::Capability::Pointer);
        if have_pointer && state.pointer.is_none() {
            let ptr = seat.get_pointer(qh, ());
            tracing::debug!("Got pointer from seat");
            state.pointer = Some(ptr);
        } else if !have_pointer && let Some(ptr) = state.pointer.take() {
            ptr.release();
            tracing::debug!("Released pointer");
        }
    }
}

/// `wl_keyboard` events — keymap, modifier state, and key presses.
impl Dispatch<wl_keyboard::WlKeyboard, ()> for WaylandState {
    fn event(
        state: &mut Self,
        _proxy: &wl_keyboard::WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            // ── Keymap ────────────────────────────────────────────────────────
            wl_keyboard::Event::Keymap { format, fd, size } => {
                tracing::debug!("wl_keyboard: keymap event size={size} bytes");
                if !matches!(
                    format,
                    wayland_client::WEnum::Value(wl_keyboard::KeymapFormat::XkbV1)
                ) {
                    tracing::warn!("Unsupported keymap format; ignoring");
                    return;
                }
                state.keyboard_state.load_keymap_from_fd(fd, size);
                tracing::debug!(
                    "wl_keyboard: keymap processed, is_ready={}",
                    state.keyboard_state.is_ready()
                );
            }

            // ── Enter / Leave ─────────────────────────────────────────────────
            wl_keyboard::Event::Enter { .. } => {
                tracing::debug!("wl_keyboard: Enter (surface gained keyboard focus)");
            }
            wl_keyboard::Event::Leave { .. } => {
                tracing::debug!("wl_keyboard: Leave (surface lost keyboard focus)");
                // A key held now is released elsewhere; don't repeat it forever.
                state.keyboard_state.stop_repeat();
            }

            // ── Key ───────────────────────────────────────────────────────────
            wl_keyboard::Event::Key {
                key,
                state: wayland_client::WEnum::Value(key_state),
                ..
            } => {
                // XKB keycode = evdev key + 8.
                let keycode = key + 8;
                tracing::debug!(
                    "wl_keyboard: Key event — evdev={key} xkb_keycode={keycode} state={key_state:?} \
                     keyboard_ready={}",
                    state.keyboard_state.is_ready()
                );

                match key_state {
                    wl_keyboard::KeyState::Released => {
                        state.keyboard_state.disarm_repeat(keycode);
                    }
                    wl_keyboard::KeyState::Pressed => {
                        if state.keyboard_state.key_repeats(keycode)
                            && state.keyboard_state.repeat.rate != 0
                        {
                            state.keyboard_state.arm_repeat(keycode);
                        }
                        press(state, keycode);
                    }
                    _ => {}
                }
            }

            // ── Modifiers ─────────────────────────────────────────────────────
            wl_keyboard::Event::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                state.keyboard_state.update_modifiers(
                    mods_depressed,
                    mods_latched,
                    mods_locked,
                    group,
                );
            }

            // ── Repeat info ───────────────────────────────────────────────────
            wl_keyboard::Event::RepeatInfo { rate, delay } => {
                state.keyboard_state.set_repeat_info(rate, delay);
            }

            _ => {}
        }
    }
}

/// Pointer events — only `enter` is meaningful (cursor hiding).
///
/// All other events (`leave`, `motion`, `button`, `axis`, `frame`, …) are
/// intentionally left blank.
impl Dispatch<wl_pointer::WlPointer, ()> for WaylandState {
    fn event(
        state: &mut Self,
        pointer: &wl_pointer::WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Enter { serial, .. } = event
            && state.hide_cursor
        {
            pointer.set_cursor(serial, None, 0, 0);
        }
    }
}

/// Output events populate [`OutputInfo`] entries; index is passed as user data.
impl Dispatch<wl_output::WlOutput, usize> for WaylandState {
    fn event(
        state: &mut Self,
        _proxy: &wl_output::WlOutput,
        event: wl_output::Event,
        data: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(info) = state.outputs.get_mut(*data) else {
            return;
        };
        match event {
            wl_output::Event::Name { name } => {
                info.name = name;
            }
            wl_output::Event::Scale { factor } => {
                info.scale = factor;
            }
            wl_output::Event::Mode {
                flags: wayland_client::WEnum::Value(m),
                width,
                height,
                ..
            } if m.contains(wl_output::Mode::Current) => {
                // Only record the mode that is currently active.
                info.width = width;
                info.height = height;
            }
            wl_output::Event::Geometry {
                transform: wayland_client::WEnum::Value(t),
                ..
            } => {
                info.transform = t;
            }
            wl_output::Event::Done => {
                tracing::debug!(
                    "Output {}: {:?} {}x{} scale={} transform={:?}",
                    data,
                    info.name,
                    info.width,
                    info.height,
                    info.scale,
                    info.transform,
                );
            }
            _ => {}
        }
    }
}

// `zxdg_output_manager_v1` has no events; impl required but never called.
impl Dispatch<zxdg_output_manager_v1::ZxdgOutputManagerV1, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &zxdg_output_manager_v1::ZxdgOutputManagerV1,
        _event: zxdg_output_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// `zxdg_output_v1` events — record the output's logical size; the index into
/// [`WaylandState::outputs`] is passed as user data.
impl Dispatch<zxdg_output_v1::ZxdgOutputV1, usize> for WaylandState {
    fn event(
        state: &mut Self,
        _: &zxdg_output_v1::ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        data: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zxdg_output_v1::Event::LogicalSize { width, height } = event
            && let Some(info) = state.outputs.get_mut(*data)
        {
            info.xdg_logical_size = Some((width, height));
            tracing::debug!("Output {data}: logical size {width}×{height}");
        }
    }
}

// `zwlr_layer_shell_v1` has no events; impl required but never called.
impl Dispatch<zwlr_layer_shell_v1::ZwlrLayerShellV1, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &zwlr_layer_shell_v1::ZwlrLayerShellV1,
        _event: zwlr_layer_shell_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// Layer surface configure / close — core of the launcher window lifecycle.
impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for WaylandState {
    fn event(
        state: &mut Self,
        proxy: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                if width == 0 || height == 0 {
                    tracing::debug!("Layer surface configure: deferred (0×0)");
                    return;
                }
                tracing::debug!("Layer surface configure: {width}×{height} serial={serial}");
                proxy.ack_configure(serial);
                if let Some(s) = state.surface.as_mut() {
                    s.width = width;
                    s.height = height;
                    s.configured = true;
                }
            }
            zwlr_layer_surface_v1::Event::Closed => {
                tracing::debug!("Layer surface closed");
                state.closed = true;
            }
            _ => {}
        }
    }
}

/// `wl_surface` enter/leave events (output changes) — intentionally blank.
impl Dispatch<wl_surface::WlSurface, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_surface::WlSurface,
        _event: wl_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// `wl_shm_pool` has no events; impl required but never called.
impl Dispatch<wl_shm_pool::WlShmPool, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_shm_pool::WlShmPool,
        _event: wl_shm_pool::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// `wl_buffer` release event — compositor is done with the buffer.
impl Dispatch<wl_buffer::WlBuffer, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        _event: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

// `wp_viewporter` has no events; impl required but never called.
impl Dispatch<wp_viewporter::WpViewporter, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wp_viewporter::WpViewporter,
        _event: wp_viewporter::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

// `wp_fractional_scale_manager_v1` has no events; impl required but never called.
impl Dispatch<wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
        _event: wp_fractional_scale_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// `wp_fractional_scale_v1::preferred_scale` — store the compositor's preferred
/// scale factor (numerator / 120) so [`surface::create_surface`] can compute
/// correct physical buffer dimensions.
impl Dispatch<wp_fractional_scale_v1::WpFractionalScaleV1, ()> for WaylandState {
    fn event(
        state: &mut Self,
        _: &wp_fractional_scale_v1::WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event {
            tracing::debug!(
                "wp_fractional_scale_v1 preferred_scale = {scale} (×{:.4})",
                scale as f64 / 120.0
            );
            state.fractional_scale = scale;
        }
    }
}

/// `wp_viewport` has no client events; impl required by the dispatch machinery.
impl Dispatch<wp_viewport::WpViewport, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wp_viewport::WpViewport,
        _event: wp_viewport::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

// ── Clipboard dispatch ────────────────────────────────────────────────────────

/// `wl_data_device_manager` has no events; impl required by dispatch machinery.
#[cfg(feature = "clipboard")]
impl Dispatch<wl_data_device_manager::WlDataDeviceManager, ()> for WaylandState {
    fn event(
        _: &mut Self,
        _: &wl_data_device_manager::WlDataDeviceManager,
        _event: wl_data_device_manager::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

/// `wl_data_device` events — track the current clipboard selection offer.
///
/// `DataOffer` creates a new offer object (opcode 0) and replaces the
/// previous one.  `Selection` with `None` clears the current selection.
/// `Enter` (DnD) is rejected.  `Leave`, `Motion`, `Drop` are blank.
#[cfg(feature = "clipboard")]
impl Dispatch<wl_data_device::WlDataDevice, ()> for WaylandState {
    fn event(
        state: &mut Self,
        _proxy: &wl_data_device::WlDataDevice,
        event: wl_data_device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            // A new offer object was created; replace the old one.
            wl_data_device::Event::DataOffer { id } => {
                state.clipboard.reset();
                state.clipboard.offer = Some(id);
                tracing::debug!("wl_data_device: new data_offer");
            }

            // The compositor announces the current clipboard selection.
            wl_data_device::Event::Selection { id } if id.is_none() => {
                state.clipboard.reset();
                tracing::debug!("wl_data_device: selection cleared");
                // If Some: the offer was already stored by DataOffer; no action.
            }

            // DnD drag enters our surface — reject it (we don't support DnD).
            wl_data_device::Event::Enter {
                serial,
                id: Some(offer),
                ..
            } => {
                offer.accept(serial, None);
            }

            // Leave / Motion / Drop: deliberately blank.
            _ => {}
        }
    }

    // The `DataOffer` event (opcode 0) creates a new `wl_data_offer` object.
    // Provide user-data type `()` for its dispatch.
    wayland_client::event_created_child!(WaylandState, wl_data_device::WlDataDevice, [
        0 => (wl_data_offer::WlDataOffer, ())
    ]);
}

/// `wl_data_offer` events — negotiate MIME type for the current selection.
///
/// `Offer` events arrive immediately after the offer object is created and
/// announce which MIME types the clipboard source supports.  We prefer
/// `text/plain;charset=utf-8` and fall back to `text/plain`.
/// `SourceActions` and `Action` are DnD-only; ignored.
#[cfg(feature = "clipboard")]
impl Dispatch<wl_data_offer::WlDataOffer, ()> for WaylandState {
    fn event(
        state: &mut Self,
        _proxy: &wl_data_offer::WlDataOffer,
        event: wl_data_offer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = event {
            let current = state.clipboard.mime_type.as_deref();
            if mime_type == clipboard::MIME_TEXT_UTF8 {
                // UTF-8 is the best option; always upgrade to it.
                state.clipboard.mime_type = Some(mime_type);
            } else if mime_type == clipboard::MIME_TEXT_PLAIN
                && current != Some(clipboard::MIME_TEXT_UTF8)
            {
                // Accept plain text only if we haven't seen UTF-8 yet.
                state.clipboard.mime_type = Some(mime_type);
            }
        }
        // SourceActions and Action events are DnD-only; intentionally blank.
    }
}

// ── Events ────────────────────────────────────────────────────────────────────

/// What the user did, for the frontend to act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A key was pressed, or repeats.
    Key {
        /// Control is held.
        ctrl: bool,
        /// Alt is held.
        alt: bool,
        /// Shift is held.
        shift: bool,
        /// The key's evdev code (see [`crate::evdev`]), or `u32::MAX` when a layout-bound
        /// key has none.
        key: u32,
        /// The character it types, as a Unicode scalar value; 0 for none.
        ch: u32,
    },
    /// Pasted text arrived (feature `clipboard`); more may follow.
    Paste(String),
    /// The paste ended.
    PasteEnd,
}

/// Queues the press of the XKB `keycode` as an [`Event::Key`], with the modifiers held
/// and the character it types.
///
/// Called from the `wl_keyboard::key` event handler and from the key-repeat
/// ticker in the main event loop. Dropped while no keymap has arrived.
pub fn press(state: &mut WaylandState, keycode: u32) {
    if !state.keyboard_state.is_ready() {
        tracing::warn!(
            "handle_keypress: keyboard not ready (keymap not loaded yet), dropping keycode={keycode}"
        );
        return;
    }

    let ctrl = state.keyboard_state.mod_ctrl();
    let alt = state.keyboard_state.mod_alt();
    let shift = state.keyboard_state.mod_shift();
    let ch = state.keyboard_state.key_get_utf32(keycode);
    let key = state.keyboard_state.keycode_to_linux_key(keycode);

    tracing::debug!(
        "handle_keypress: xkb_keycode={keycode} linux_key={key} ch=U+{ch:04X} \
         ctrl={ctrl} alt={alt} shift={shift}"
    );

    state.events.push(Event::Key {
        ctrl,
        alt,
        shift,
        key,
        ch,
    });
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Connect to the Wayland compositor, bind all required globals, and return
/// the populated [`WaylandState`] with the live [`EventQueue`].
///
/// Performs two roundtrips: the first binds globals, the second receives
/// output scale/mode/name events.
///
/// # Errors
///
/// Returns [`Error::Wayland`] if the compositor cannot be reached or a
/// required global (`wl_compositor`, `wl_shm`, `wl_seat`,
/// `zwlr_layer_shell_v1`) is absent.
pub fn connect() -> Result<(WaylandState, EventQueue<WaylandState>)> {
    let connection = Connection::connect_to_env().map_err(|e| Error::Wayland(e.to_string()))?;
    tracing::debug!("Connected to Wayland display");

    let mut event_queue: EventQueue<WaylandState> = connection.new_event_queue();
    let qh = event_queue.handle();
    connection.display().get_registry(&qh, ());

    let mut state = WaylandState::new(connection);

    tracing::debug!("First roundtrip: binding globals");
    event_queue
        .roundtrip(&mut state)
        .map_err(|e| Error::Wayland(e.to_string()))?;
    tracing::debug!("First roundtrip done");

    // Ask for each output's logical size; it arrives in the next roundtrip.
    if let Some(manager) = state.xdg_output_manager.as_ref() {
        for (i, info) in state.outputs.iter().enumerate() {
            manager.get_xdg_output(&info.output, &qh, i);
        }
    }

    tracing::debug!("Second roundtrip: receiving output info");
    event_queue
        .roundtrip(&mut state)
        .map_err(|e| Error::Wayland(e.to_string()))?;
    tracing::debug!("Second roundtrip done");

    // Validate required globals.
    if state.compositor.is_none() {
        return Err(Error::Wayland("wl_compositor not advertised".into()));
    }
    if state.shm.is_none() {
        return Err(Error::Wayland("wl_shm not advertised".into()));
    }
    if state.seat.is_none() {
        return Err(Error::Wayland("wl_seat not advertised".into()));
    }
    if state.layer_shell.is_none() {
        return Err(Error::Wayland(
            "zwlr_layer_shell_v1 not advertised (is this a wlroots compositor?)".into(),
        ));
    }

    tracing::debug!(
        "Globals ready — compositor: ✓  shm: ✓  seat: ✓  layer_shell: ✓  \
         viewporter: {}  fractional_scale: {}  outputs: {}",
        state.viewporter.is_some(),
        state.fractional_scale_manager.is_some(),
        state.outputs.len(),
    );

    // Create a data device so the compositor delivers clipboard selection events.
    #[cfg(feature = "clipboard")]
    if let (Some(manager), Some(seat)) = (state.data_device_manager.as_ref(), state.seat.as_ref()) {
        let device = manager.get_data_device(seat, &qh, ());
        state.data_device = Some(device);
        tracing::debug!("Created wl_data_device for clipboard");
    } else {
        tracing::warn!(
            "wl_data_device_manager not advertised by compositor; \
             clipboard (paste) will be unavailable"
        );
    }

    Ok((state, event_queue))
}

/// Read available clipboard data from the active paste pipe and queue the
/// decoded text as an [`Event::Paste`].
///
/// Should be called from the main event loop whenever the clipboard fd may
/// be readable (after a blocking poll that includes the fd, or after any
/// Wayland dispatch when a paste is in progress).  The fd is opened with
/// `O_NONBLOCK`, so this function returns immediately when no data is
/// available (`EAGAIN`).
///
/// On EOF the pipe is closed and [`Event::PasteEnd`] queued.  On a read error
/// the paste is cancelled.
#[cfg(feature = "clipboard")]
pub fn read_clipboard(state: &mut WaylandState) {
    let Some(fd) = state.clipboard.read_fd.as_ref() else {
        return;
    };

    let mut buf = [0u8; 4096];
    match rustix::io::read(fd, &mut buf) {
        Ok(0) => {
            // EOF — compositor finished writing; paste is complete.
            state.clipboard.finish_paste();
            state.events.push(Event::PasteEnd);
            tracing::debug!("Clipboard paste complete (EOF)");
        }
        Ok(n) => {
            // Insert the received text at the cursor; a character split
            // across reads is completed by the next one.
            let text = state.clipboard.decode(&buf[..n]);
            state.events.push(Event::Paste(text));
        }
        Err(rustix::io::Errno::AGAIN) => {
            // No data available right now — will retry on next poll wakeup.
            // (On Linux EAGAIN == EWOULDBLOCK.)
        }
        Err(e) => {
            tracing::error!("Failed to read clipboard: {e}");
            state.clipboard.finish_paste();
        }
    }
}
