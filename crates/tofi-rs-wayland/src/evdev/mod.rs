//! Linux evdev key codes (`linux/input-event-codes.h`): the keys a keysym is mapped to
//! when bindings follow the layout instead of the physical keys. Fixed by the kernel's
//! ABI; the key bindings in tofi-rs-core use the same numbers.

/// The evdev code of Esc.
pub const KEY_ESC: u32 = 1;
/// The evdev code of Backspace.
pub const KEY_BACKSPACE: u32 = 14;
/// The evdev code of Tab.
pub const KEY_TAB: u32 = 15;
/// The evdev code of Enter.
pub const KEY_ENTER: u32 = 28;
/// The evdev code of `[`.
pub const KEY_LEFTBRACE: u32 = 26;
/// The evdev code of B.
pub const KEY_B: u32 = 48;
/// The evdev code of C.
pub const KEY_C: u32 = 46;
/// The evdev code of F.
pub const KEY_F: u32 = 33;
/// The evdev code of G.
pub const KEY_G: u32 = 34;
/// The evdev code of H.
pub const KEY_H: u32 = 35;
/// The evdev code of J.
pub const KEY_J: u32 = 36;
/// The evdev code of K.
pub const KEY_K: u32 = 37;
/// The evdev code of L.
pub const KEY_L: u32 = 38;
/// The evdev code of M.
pub const KEY_M: u32 = 50;
/// The evdev code of N.
pub const KEY_N: u32 = 49;
/// The evdev code of P.
pub const KEY_P: u32 = 25;
/// The evdev code of U.
pub const KEY_U: u32 = 22;
/// The evdev code of V.
pub const KEY_V: u32 = 47;
/// The evdev code of W.
pub const KEY_W: u32 = 17;
/// The evdev code of Home.
pub const KEY_HOME: u32 = 102;
/// The evdev code of Up.
pub const KEY_UP: u32 = 103;
/// The evdev code of Page Up.
pub const KEY_PAGEUP: u32 = 104;
/// The evdev code of Left.
pub const KEY_LEFT: u32 = 105;
/// The evdev code of Right.
pub const KEY_RIGHT: u32 = 106;
/// The evdev code of Down.
pub const KEY_DOWN: u32 = 108;
/// The evdev code of Page Down.
pub const KEY_PAGEDOWN: u32 = 109;
/// The evdev code of Enter on the keypad.
pub const KEY_KPENTER: u32 = 96;
