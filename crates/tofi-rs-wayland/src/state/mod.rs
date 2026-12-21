//! The connection: globals, outputs, the seat's keyboard and pointer, the clipboard, and
//! what the compositor says, kept in [`WaylandState`].
//!
//! - [`connect`] establishes a connection and binds the globals through
//!   smithay-client-toolkit (sctk), which also tracks the outputs, the seat and the
//!   layer surface's configures.
//! - Key presses and pasted text are queued as [`Event`]s for the frontend.
//!
//! Raw dispatch is left for what sctk doesn't wrap, or wraps in a way that doesn't fit:
//! fractional scaling and the viewporter (not in sctk), and the keyboard (sctk's needs
//! its xkbcommon feature and repeats keys only through calloop; tofi-rs keeps its own
//! keymap, repeat timer and physical keybindings).

use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState};
#[cfg(feature = "clipboard")]
use smithay_client_toolkit::data_device_manager::{
    DataDeviceManagerState,
    data_device::{DataDevice, DataDeviceHandler},
    data_offer::{DataOfferHandler, DragOffer},
};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::pointer::cursor_shape::CursorShapeManager;
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind, PointerHandler};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::wlr_layer::{
    LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure,
};
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};
use wayland_client::globals::registry_queue_init;
#[cfg(feature = "clipboard")]
use wayland_client::protocol::wl_data_device;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    protocol::{wl_buffer, wl_keyboard, wl_output, wl_pointer, wl_seat, wl_surface},
};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
    Shape, WpCursorShapeDeviceV1,
};
use wayland_protocols::wp::{
    fractional_scale::v1::client::{wp_fractional_scale_manager_v1, wp_fractional_scale_v1},
    viewporter::client::{wp_viewport, wp_viewporter},
};

#[cfg(feature = "clipboard")]
use crate::clipboard;
use crate::output::OutputInfo;
use crate::surface;
use crate::{Error, Result};

/// Re-export of the layer-surface anchor bitflag type so callers need no direct
/// smithay-client-toolkit dependency.
pub use smithay_client_toolkit::shell::wlr_layer::Anchor;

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
    registry: RegistryState,
    output_state: OutputState,
    seat_state: SeatState,
    /// `wl_compositor`, through sctk — required for surface creation.
    pub compositor: CompositorState,
    /// `wl_shm`, through sctk — required for SHM buffer allocation.
    pub shm: Shm,
    /// The seat whose keyboard and pointer are used.
    pub seat: Option<wl_seat::WlSeat>,
    /// `zwlr_layer_shell_v1`, through sctk — required for the launcher layer surface.
    pub layer_shell: LayerShell,
    /// `wp_viewporter` — optional; used for fractional HiDPI.
    pub viewporter: Option<wp_viewporter::WpViewporter>,
    /// `wp_fractional_scale_manager_v1` — optional; HiDPI support.
    pub fractional_scale_manager:
        Option<wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1>,
    /// `wp_cursor_shape_manager_v1` — optional; the pointer's arrow on enter.
    cursor_shape: Option<CursorShapeManager>,
    /// Every output, with its name, mode, scale and logical size (sctk tracks them,
    /// through `zxdg_output_v1` where there is one).
    pub outputs: Vec<OutputInfo>,

    /// `wl_keyboard` obtained from `wl_seat` capabilities.
    pub keyboard: Option<wl_keyboard::WlKeyboard>,

    /// `wl_data_device_manager`, through sctk — required for clipboard.
    #[cfg(feature = "clipboard")]
    pub data_device_manager: Option<DataDeviceManagerState>,
    /// The seat's data device; delivers selection events.
    #[cfg(feature = "clipboard")]
    pub data_device: Option<DataDevice>,
    /// Clipboard paste state — current offer and active paste pipe.
    #[cfg(feature = "clipboard")]
    pub clipboard: clipboard::ClipboardState,

    /// `wl_pointer` obtained from `wl_seat` capabilities, and its cursor-shape device.
    pub pointer: Option<wl_pointer::WlPointer>,
    cursor_device: Option<WpCursorShapeDeviceV1>,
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
    /// The integer scale the compositor prefers for the launcher's surface
    /// (`wl_surface.preferred_buffer_scale`, or the outputs it is on, as sctk tracks
    /// it); `None` until it says.
    pub surface_scale: Option<i32>,
}

impl WaylandState {
    /// The events queued since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The outputs as sctk knows them now.
    fn refresh_outputs(&mut self) {
        self.outputs = self
            .output_state
            .outputs()
            .filter_map(|output| {
                let info = self.output_state.info(&output)?;
                Some(OutputInfo::from_sctk(output, &info))
            })
            .collect();
    }
}

/// A required global the compositor lacks.
fn missing<E: std::fmt::Display>(global: &'static str) -> impl FnOnce(E) -> Error {
    move |e| Error::Wayland(format!("{global} not advertised: {e}"))
}

// ── sctk handlers ────────────────────────────────────────────────────────────

impl CompositorHandler for WaylandState {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        surface: &wl_surface::WlSurface,
        factor: i32,
    ) {
        if self
            .surface
            .as_ref()
            .is_some_and(|s| &s.wl_surface == surface)
        {
            tracing::debug!("Preferred integer scale {factor}");
            self.surface_scale = Some(factor);
        }
    }

    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }

    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}

    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }

    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for WaylandState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, output: wl_output::WlOutput) {
        if output.version() < 4 {
            tracing::warn!(
                "Compositor advertises wl_output v{} < 4; output name selection will not work",
                output.version()
            );
        }
        self.refresh_outputs();
    }

    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {
        self.refresh_outputs();
    }

    fn output_destroyed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        self.outputs.retain(|o| o.output != output);
    }
}

/// Layer surface configure / close — core of the launcher window lifecycle. sctk
/// acknowledges every configure.
impl LayerShellHandler for WaylandState {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        tracing::debug!("Layer surface closed");
        self.closed = true;
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        configure: LayerSurfaceConfigure,
        serial: u32,
    ) {
        let (width, height) = configure.new_size;
        if width == 0 || height == 0 {
            tracing::debug!("Layer surface configure: 0×0, the requested size stands");
            return;
        }
        tracing::debug!("Layer surface configure: {width}×{height} serial={serial}");
        if let Some(s) = self.surface.as_mut() {
            s.width = width;
            s.height = height;
            s.configured = true;
        }
    }
}

impl SeatHandler for WaylandState {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: wl_seat::WlSeat) {
        if self.seat.is_none() {
            self.seat = Some(seat);
        }
    }

    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if self.seat.get_or_insert_with(|| seat.clone()) != &seat {
            return;
        }
        if capability == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = Some(seat.get_keyboard(qh, ()));
            tracing::debug!("Got keyboard from seat");
        }
        if capability == Capability::Pointer && self.pointer.is_none() {
            match self.seat_state.get_pointer(qh, &seat) {
                Ok(pointer) => {
                    self.cursor_device = self
                        .cursor_shape
                        .as_ref()
                        .map(|manager| manager.get_shape_device(&pointer, qh));
                    self.pointer = Some(pointer);
                    tracing::debug!("Got pointer from seat");
                }
                Err(e) => tracing::debug!("No pointer: {e}"),
            }
        }
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if self.seat.as_ref() != Some(&seat) {
            return;
        }
        if capability == Capability::Keyboard
            && let Some(kb) = self.keyboard.take()
        {
            kb.release();
            tracing::debug!("Released keyboard");
        }
        if capability == Capability::Pointer
            && let Some(ptr) = self.pointer.take()
        {
            if let Some(device) = self.cursor_device.take() {
                device.destroy();
            }
            ptr.release();
            tracing::debug!("Released pointer");
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, seat: wl_seat::WlSeat) {
        if self.seat.as_ref() == Some(&seat) {
            self.seat = None;
        }
    }
}

/// Pointer events — only `enter` is meaningful: the cursor is hidden, or set to the
/// default arrow (it is the client's to set on enter; without it, it keeps whatever the
/// surface it came from showed).
impl PointerHandler for WaylandState {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        pointer: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            if let PointerEventKind::Enter { serial } = event.kind {
                if self.hide_cursor {
                    pointer.set_cursor(serial, None, 0, 0);
                } else if let Some(device) = &self.cursor_device {
                    device.set_shape(serial, Shape::Default);
                }
            }
        }
    }
}

impl ShmHandler for WaylandState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

#[cfg(feature = "clipboard")]
impl DataDeviceHandler for WaylandState {
    // Drag and drop is not supported: an offer that is not accepted is refused.
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
        _: f64,
        _: f64,
        _: &wl_surface::WlSurface,
    ) {
    }

    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_data_device::WlDataDevice) {}

    fn motion(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
        _: f64,
        _: f64,
    ) {
    }

    /// The compositor announced the clipboard selection: keep its offer and the best
    /// text MIME type it has.
    fn selection(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
    ) {
        self.clipboard.reset();
        let Some(offer) = self
            .data_device
            .as_ref()
            .and_then(|device| device.data().selection_offer())
        else {
            tracing::debug!("wl_data_device: selection cleared");
            return;
        };
        self.clipboard.mime_type = offer.with_mime_types(clipboard::pick_mime_type);
        self.clipboard.offer = Some(offer.inner().clone());
        tracing::debug!(
            "wl_data_device: new selection, mime={:?}",
            self.clipboard.mime_type
        );
    }

    fn drop_performed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_data_device::WlDataDevice,
    ) {
    }
}

#[cfg(feature = "clipboard")]
impl DataOfferHandler for WaylandState {
    fn source_actions(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: smithay_client_toolkit::reexports::client::protocol::wl_data_device_manager::DndAction,
    ) {
    }

    fn selected_action(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &mut DragOffer,
        _: smithay_client_toolkit::reexports::client::protocol::wl_data_device_manager::DndAction,
    ) {
    }
}

impl ProvidesRegistryState for WaylandState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }

    registry_handlers![OutputState, SeatState];
}

delegate_registry!(WaylandState);
delegate_dispatch2!(WaylandState);

// ── Raw dispatch: what sctk doesn't wrap ─────────────────────────────────────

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

/// `wl_buffer` release event — the double-buffered pool flips regardless.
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

wayland_client::delegate_noop!(WaylandState: ignore wp_viewporter::WpViewporter);
wayland_client::delegate_noop!(WaylandState: ignore wp_viewport::WpViewport);
wayland_client::delegate_noop!(WaylandState: ignore wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1);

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

/// Connect to the Wayland compositor, bind the globals through sctk, and return
/// the populated [`WaylandState`] with the live [`EventQueue`].
///
/// sctk's registry roundtrip binds the globals; two more receive the outputs' names,
/// modes, scales and logical sizes.
///
/// # Errors
///
/// Returns [`Error::Wayland`] if the compositor cannot be reached or a
/// required global (`wl_compositor`, `wl_shm`, `wl_seat`,
/// `zwlr_layer_shell_v1`) is absent.
pub fn connect() -> Result<(WaylandState, EventQueue<WaylandState>)> {
    let connection = Connection::connect_to_env().map_err(|e| Error::Wayland(e.to_string()))?;
    tracing::debug!("Connected to Wayland display");

    let (globals, mut event_queue) = registry_queue_init::<WaylandState>(&connection)
        .map_err(|e| Error::Wayland(e.to_string()))?;
    let qh = event_queue.handle();

    let compositor = CompositorState::bind(&globals, &qh).map_err(missing("wl_compositor"))?;
    let shm = Shm::bind(&globals, &qh).map_err(missing("wl_shm"))?;
    let layer_shell = LayerShell::bind(&globals, &qh).map_err(missing(
        "zwlr_layer_shell_v1 (is this a wlroots compositor?)",
    ))?;
    // sctk announces only seats that come later through `new_seat`.
    let seat_state = SeatState::new(&globals, &qh);
    let seat = seat_state.seats().next();
    if seat.is_none() {
        return Err(Error::Wayland("wl_seat not advertised".into()));
    }

    let mut state = WaylandState {
        connection: connection.clone(),
        registry: RegistryState::new(&globals),
        output_state: OutputState::new(&globals, &qh),
        seat_state,
        compositor,
        shm,
        seat,
        layer_shell,
        viewporter: globals.bind(&qh, 1..=1, ()).ok(),
        fractional_scale_manager: globals.bind(&qh, 1..=1, ()).ok(),
        cursor_shape: CursorShapeManager::bind(&globals, &qh).ok(),
        outputs: Vec::new(),
        keyboard: None,
        #[cfg(feature = "clipboard")]
        data_device_manager: DataDeviceManagerState::bind(&globals, &qh).ok(),
        #[cfg(feature = "clipboard")]
        data_device: None,
        #[cfg(feature = "clipboard")]
        clipboard: clipboard::ClipboardState::default(),
        pointer: None,
        cursor_device: None,
        hide_cursor: false,
        keyboard_state: crate::keyboard::KeyboardState::new(true),
        events: Vec::new(),
        physical_keybindings: true,
        surface: None,
        closed: false,
        fractional_scale: 0,
        surface_scale: None,
    };

    tracing::debug!("Roundtrips: receiving output info");
    for _ in 0..2 {
        event_queue
            .roundtrip(&mut state)
            .map_err(|e| Error::Wayland(e.to_string()))?;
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
        state.data_device = Some(manager.get_data_device(&qh, seat));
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
