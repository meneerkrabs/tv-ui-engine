//! Input abstraction: LG remote keys, keyboard keys and modifiers.
//!
//! No SDL linkage is needed. The SDL backend translates raw `SDL_KeyboardEvent`
//! data into [`Key`] via [`map_key_with`]; the same function is used by tests on
//! the host, which is why it takes the raw scancode/keycode pair explicitly.
//!
//! # webOS key delivery
//!
//! LG's SDL2 port puts the raw webOS keycode in `keysym.sym` for special keys
//! (arrows are 37–40, OK is 13, Back is 461, the colour buttons are 403–406,
//! media keys 412/415/417/19). Those numbers collide with printable ASCII on a
//! desktop keyboard (`37` is `%`, `33` is `!`), so the raw-code table is only
//! consulted when the crate is built with `--features webos` — on the TV there
//! is no keyboard that could type those characters anyway, and text entry goes
//! through on-screen-keyboard text events.

/// Raw webOS/LG keycodes, for reference and for callers that need them.
pub mod keycode {
    // Navigation and confirmation.
    pub const LEFT: i32 = 37;
    pub const UP: i32 = 38;
    pub const RIGHT: i32 = 39;
    pub const DOWN: i32 = 40;
    pub const OK: i32 = 13;

    // System / navigation.
    pub const BACK: i32 = 461;
    pub const INFO: i32 = 457;
    pub const MENU: i32 = 458;
    pub const CHANNEL_UP: i32 = 33;
    pub const CHANNEL_DOWN: i32 = 34;

    // Media transport.
    pub const PLAY: i32 = 415;
    pub const PAUSE: i32 = 19;
    pub const STOP: i32 = 413;
    pub const REWIND: i32 = 412;
    pub const FAST_FORWARD: i32 = 417;
    pub const RECORD: i32 = 414;

    // Magic Remote colour buttons.
    pub const RED: i32 = 403;
    pub const GREEN: i32 = 404;
    pub const YELLOW: i32 = 405;
    pub const BLUE: i32 = 406;

    /// LG number row: webOS reports `KEY_1`..`KEY_9` as 2..=10 and `KEY_0` as 11.
    pub const DIGIT_1: i32 = 2;
    pub const DIGIT_9: i32 = 10;
    pub const DIGIT_0: i32 = 11;
}

/// SDL scancodes for the keys we care about (physical positions).
mod scancode {
    pub const BACKSPACE: i32 = 42;
    pub const TAB: i32 = 43;
    pub const SPACE: i32 = 44;
    pub const RETURN: i32 = 40;
    pub const ESCAPE: i32 = 41;
    pub const RIGHT: i32 = 79;
    pub const LEFT: i32 = 80;
    pub const DOWN: i32 = 81;
    pub const UP: i32 = 82;
    pub const Q: i32 = 20;
}

/// SDL virtual keycodes (`SDLK_*`) we map explicitly.
mod sym {
    pub const BACKSPACE: i32 = 8;
    pub const TAB: i32 = 9;
    pub const RETURN: i32 = 13;
    pub const ESCAPE: i32 = 27;
    pub const SPACE: i32 = 32;
    pub const RIGHT: i32 = 1_073_741_903;
    pub const LEFT: i32 = 1_073_741_904;
    pub const DOWN: i32 = 1_073_741_905;
    pub const UP: i32 = 1_073_741_906;
    pub const PAGE_UP: i32 = 1_073_741_909;
    pub const PAGE_DOWN: i32 = 1_073_741_910;
    pub const KP_ENTER: i32 = 1_073_741_912;
    pub const KP_0: i32 = 1_073_741_922;
    pub const KP_9: i32 = 1_073_741_931;
}

/// A logical key on the TV remote or a development keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    /// OK / Enter / D-pad centre.
    Ok,
    /// webOS Back (461). The app decides whether it navigates or exits.
    Back,
    Play,
    Pause,
    Stop,
    Rewind,
    FastForward,
    Record,
    /// Magic Remote colour buttons.
    Red,
    Green,
    Yellow,
    Blue,
    Info,
    Menu,
    ChannelUp,
    ChannelDown,
    Digit(u8),
    Backspace,
    Tab,
    Space,
    Escape,
    /// Printable ASCII (host development keyboards, on-screen keyboard keys).
    Ascii(char),
    /// Anything else; carries the raw `keysym.sym` so callers can log it.
    Unknown(i32),
}

impl Key {
    /// Human-readable name for logs and the smoke window title.
    pub fn name(&self) -> String {
        match self {
            Key::Up => "Up".into(),
            Key::Down => "Down".into(),
            Key::Left => "Left".into(),
            Key::Right => "Right".into(),
            Key::Ok => "Ok".into(),
            Key::Back => "Back".into(),
            Key::Play => "Play".into(),
            Key::Pause => "Pause".into(),
            Key::Stop => "Stop".into(),
            Key::Rewind => "Rewind".into(),
            Key::FastForward => "FastForward".into(),
            Key::Record => "Record".into(),
            Key::Red => "Red".into(),
            Key::Green => "Green".into(),
            Key::Yellow => "Yellow".into(),
            Key::Blue => "Blue".into(),
            Key::Info => "Info".into(),
            Key::Menu => "Menu".into(),
            Key::ChannelUp => "ChannelUp".into(),
            Key::ChannelDown => "ChannelDown".into(),
            Key::Digit(digit) => format!("Digit{digit}"),
            Key::Backspace => "Backspace".into(),
            Key::Tab => "Tab".into(),
            Key::Space => "Space".into(),
            Key::Escape => "Escape".into(),
            Key::Ascii(ch) => format!("'{ch}'"),
            Key::Unknown(raw) => format!("Unknown({raw})"),
        }
    }

    /// True for the keys spatial navigation uses.
    pub fn is_navigation(&self) -> bool {
        matches!(self, Key::Up | Key::Down | Key::Left | Key::Right)
    }

    /// True for the media transport keys.
    pub fn is_transport(&self) -> bool {
        matches!(
            self,
            Key::Play | Key::Pause | Key::Stop | Key::Rewind | Key::FastForward | Key::Record
        )
    }
}

/// Pressed/released state of a [`KeyEvent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Pressed,
    Released,
}

/// Keyboard modifiers as reported by SDL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub gui: bool,
}

impl Modifiers {
    /// Translate SDL's `KMOD_*` bitmask (`keysym.mod`).
    pub fn from_sdl_bits(bits: u16) -> Self {
        // SDL_Keymod: LSHIFT 0x1, RSHIFT 0x2, LCTRL 0x40, RCTRL 0x80,
        // LALT 0x100, RALT 0x200, LGUI 0x400, RGUI 0x800.
        Modifiers {
            shift: bits & 0x0003 != 0,
            ctrl: bits & 0x00C0 != 0,
            alt: bits & 0x0300 != 0,
            gui: bits & 0x0C00 != 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        !(self.shift || self.ctrl || self.alt || self.gui)
    }
}

/// One key transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub state: KeyState,
    pub repeat: bool,
    /// Raw `keysym.sym` as delivered by SDL, for diagnostics.
    pub raw: i32,
    /// Raw `keysym.scancode` as delivered by SDL, for diagnostics.
    pub scancode: i32,
    pub modifiers: Modifiers,
}

/// Map SDL key data to a [`Key`], using the build's platform policy.
///
/// Host builds skip the LG raw-keycode table; `--features webos` builds enable
/// it. Use [`map_key_with`] to test both policies from one host binary.
pub fn map_key(scancode: i32, sym: i32) -> Key {
    map_key_with(scancode, sym, cfg!(feature = "webos"))
}

/// Map SDL key data to a [`Key`] with an explicit policy.
///
/// `webos_codes` enables the raw LG keycode table (arrows 37–40, Back 461,
/// media keys, colour buttons, `KEY_0..9` = 11,2..10).
pub fn map_key_with(scancode: i32, sym: i32, webos_codes: bool) -> Key {
    // 1. Physical positions win: layout-independent and identical on the TV.
    match scancode {
        scancode::UP => return Key::Up,
        scancode::DOWN => return Key::Down,
        scancode::LEFT => return Key::Left,
        scancode::RIGHT => return Key::Right,
        scancode::RETURN => return Key::Ok,
        scancode::ESCAPE => return Key::Escape,
        scancode::BACKSPACE => return Key::Backspace,
        scancode::TAB => return Key::Tab,
        scancode::SPACE => return Key::Space,
        _ => {}
    }

    // 2. SDL virtual keysyms.
    match sym {
        sym::UP => return Key::Up,
        sym::DOWN => return Key::Down,
        sym::LEFT => return Key::Left,
        sym::RIGHT => return Key::Right,
        sym::RETURN | sym::KP_ENTER => return Key::Ok,
        sym::ESCAPE => return Key::Escape,
        sym::BACKSPACE => return Key::Backspace,
        sym::TAB => return Key::Tab,
        sym::SPACE => return Key::Space,
        sym::PAGE_UP => return Key::ChannelUp,
        sym::PAGE_DOWN => return Key::ChannelDown,
        sym::KP_0..=sym::KP_9 => return Key::Digit((sym - sym::KP_0) as u8),
        _ => {}
    }

    // 3. Raw LG keycodes, only for webOS builds. LG's SDL reports the TV
    // remote keycode in `scancode` and the numeric value again in `sym` for
    // special keys (and sometimes the SDL scancode in `sym`), so accept both
    // tables on both fields.
    if webos_codes {
        match scancode {
            keycode::UP => return Key::Up,
            keycode::DOWN => return Key::Down,
            keycode::LEFT => return Key::Left,
            keycode::RIGHT => return Key::Right,
            keycode::OK => return Key::Ok,
            keycode::BACK => return Key::Back,
            keycode::RED => return Key::Red,
            keycode::GREEN => return Key::Green,
            keycode::YELLOW => return Key::Yellow,
            keycode::BLUE => return Key::Blue,
            _ => {}
        }
        // This model's Magic Remote sends OK as code 40 (twice measured
        // 2026-11-26), while its D-pad arrives as SDL scancodes 79..82. LG's
        // SDL fills `scancode` with a garbage value (> 512) for remote keys,
        // so only treat 40 as OK when the scancode is unusable; a sane SDL
        // scancode keeps the documented LG meaning (40 = Down).
        if !(0..=512).contains(&scancode) && sym == keycode::DOWN {
            return Key::Ok;
        }
        match sym {
            // LG's SDL can leave the SDL scancode in `sym` for the D-pad.
            scancode::UP => return Key::Up,
            scancode::DOWN => return Key::Down,
            scancode::LEFT => return Key::Left,
            scancode::RIGHT => return Key::Right,
            keycode::UP => return Key::Up,
            keycode::DOWN => return Key::Down,
            keycode::LEFT => return Key::Left,
            keycode::RIGHT => return Key::Right,
            keycode::OK => return Key::Ok,
            keycode::BACK => return Key::Back,
            keycode::PLAY => return Key::Play,
            keycode::PAUSE => return Key::Pause,
            keycode::STOP => return Key::Stop,
            keycode::REWIND => return Key::Rewind,
            keycode::FAST_FORWARD => return Key::FastForward,
            keycode::RECORD => return Key::Record,
            keycode::RED => return Key::Red,
            keycode::GREEN => return Key::Green,
            keycode::YELLOW => return Key::Yellow,
            keycode::BLUE => return Key::Blue,
            keycode::INFO => return Key::Info,
            keycode::MENU => return Key::Menu,
            keycode::CHANNEL_UP => return Key::ChannelUp,
            keycode::CHANNEL_DOWN => return Key::ChannelDown,
            keycode::DIGIT_0 => return Key::Digit(0),
            keycode::DIGIT_1..=keycode::DIGIT_9 => {
                return Key::Digit((sym - keycode::DIGIT_1 + 1) as u8)
            }
            _ => {}
        }
    }

    // 4. ASCII digits, then printable ASCII (host keyboards, text fields).
    if (b'0' as i32..=b'9' as i32).contains(&sym) {
        return Key::Digit((sym - b'0' as i32) as u8);
    }
    if (0x20..=0x7e).contains(&sym) {
        return Key::Ascii(char::from_u32(sym as u32).unwrap_or('?'));
    }

    Key::Unknown(sym)
}

/// Convenience for host dev: `q`/`Q` quits the smoke loop.
pub fn is_quit_key(key: Key) -> bool {
    matches!(key, Key::Escape | Key::Back)
        || matches!(key, Key::Ascii('q') | Key::Ascii('Q'))
        || matches!(key, Key::Unknown(code) if code == scancode::Q)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_by_scancode_and_keysym() {
        assert_eq!(map_key_with(scancode::UP, 0, false), Key::Up);
        assert_eq!(map_key_with(0, sym::LEFT, false), Key::Left);
        assert_eq!(map_key_with(0, sym::DOWN, false), Key::Down);
        assert_eq!(map_key_with(0, sym::RIGHT, false), Key::Right);
    }

    #[test]
    fn webos_raw_arrows_only_in_webos_mode() {
        // 37 is '%' on a desktop keyboard but LEFT on the LG remote.
        assert_eq!(map_key_with(0, 37, true), Key::Left);
        assert_eq!(map_key_with(0, 37, false), Key::Ascii('%'));
        assert_eq!(map_key_with(0, 40, true), Key::Down);
        assert_eq!(map_key_with(0, 40, false), Key::Ascii('('));
    }

    #[test]
    fn webos_arrow_forms_seen_on_the_tv() {
        // The D-pad can arrive with the SDL scancode
        // in sym (79..82) and the LG keycode in scancode (37..40), in either
        // combination.
        assert_eq!(map_key_with(0, 82, true), Key::Up);
        assert_eq!(map_key_with(0, 81, true), Key::Down);
        assert_eq!(map_key_with(0, 80, true), Key::Left);
        assert_eq!(map_key_with(0, 79, true), Key::Right);
        assert_eq!(map_key_with(38, 0, true), Key::Up);
        assert_eq!(map_key_with(37, 0, true), Key::Left);
        // Host builds keep the ASCII reading.
        assert_eq!(map_key_with(0, 82, false), Key::Ascii('R'));
        // The Magic Remote's OK is 40 with a garbage scancode; with a sane
        // scancode 40 keeps its LG meaning (Down).
        assert_eq!(map_key_with(i32::MAX, 40, true), Key::Ok);
        assert_eq!(map_key_with(0, 40, true), Key::Down);
    }

    #[test]
    fn remote_special_keys() {
        for (raw, key) in [
            (keycode::BACK, Key::Back),
            (keycode::PLAY, Key::Play),
            (keycode::PAUSE, Key::Pause),
            (keycode::STOP, Key::Stop),
            (keycode::REWIND, Key::Rewind),
            (keycode::FAST_FORWARD, Key::FastForward),
            (keycode::RECORD, Key::Record),
            (keycode::RED, Key::Red),
            (keycode::GREEN, Key::Green),
            (keycode::YELLOW, Key::Yellow),
            (keycode::BLUE, Key::Blue),
            (keycode::INFO, Key::Info),
            (keycode::MENU, Key::Menu),
            (keycode::CHANNEL_UP, Key::ChannelUp),
            (keycode::CHANNEL_DOWN, Key::ChannelDown),
            (keycode::OK, Key::Ok),
        ] {
            assert_eq!(map_key_with(0, raw, true), key, "raw keycode {raw}");
        }
    }

    #[test]
    fn webos_digits() {
        assert_eq!(map_key_with(0, keycode::DIGIT_1, true), Key::Digit(1));
        assert_eq!(map_key_with(0, keycode::DIGIT_9, true), Key::Digit(9));
        assert_eq!(map_key_with(0, keycode::DIGIT_0, true), Key::Digit(0));
        // ASCII digits still work in both modes.
        assert_eq!(map_key_with(0, b'7' as i32, true), Key::Digit(7));
        assert_eq!(map_key_with(0, b'7' as i32, false), Key::Digit(7));
    }

    #[test]
    fn host_typing_is_not_hijacked() {
        // On a host build the ASCII range stays ASCII.
        assert_eq!(map_key_with(0, b'q' as i32, false), Key::Ascii('q'));
        assert_eq!(map_key_with(0, b'!' as i32, false), Key::Ascii('!'));
        assert_eq!(map_key_with(0, 8, false), Key::Backspace);
    }

    #[test]
    fn unknown_is_preserved() {
        assert_eq!(map_key_with(0, 999_999, true), Key::Unknown(999_999));
    }

    #[test]
    fn modifiers() {
        let mods = Modifiers::from_sdl_bits(0x0041);
        assert!(mods.shift);
        assert!(mods.ctrl);
        assert!(!mods.alt);
        assert!(Modifiers::from_sdl_bits(0).is_empty());
    }

    #[test]
    fn names_and_classification() {
        assert_eq!(Key::Back.name(), "Back");
        assert_eq!(Key::Digit(3).name(), "Digit3");
        assert!(Key::Left.is_navigation());
        assert!(Key::Play.is_transport());
        assert!(!Key::Red.is_transport());
        assert!(is_quit_key(Key::Back));
        assert!(is_quit_key(Key::Ascii('q')));
        assert!(!is_quit_key(Key::Ok));
    }
}
