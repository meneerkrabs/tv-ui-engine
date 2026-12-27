//! Platform events, free of SDL types.

use crate::input::KeyEvent;

/// Straight 8-bit RGBA colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Rgba = Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const WHITE: Rgba = Rgba {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Rgba { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Rgba { r, g, b, a }
    }
}

pub use crate::Rect;

/// Lifecycle notifications, mirroring the SDL application events that the
/// webOS SDL2 port delivers (plus `LowMemory`/`Terminating` from the OS).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleEvent {
    /// The app is about to lose the foreground (pause work, keep state).
    WillEnterBackground,
    /// The app is in the background; it may not get CPU.
    DidEnterBackground,
    /// The app is coming back.
    WillEnterForeground,
    /// The app is interactive again.
    DidEnterForeground,
    /// The OS asks us to free memory.
    LowMemory,
    /// The OS is terminating the app; flush what matters now.
    Terminating,
}

/// Everything the platform layer produces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Key(KeyEvent),
    PointerMotion {
        x: i32,
        y: i32,
    },
    PointerButton {
        x: i32,
        y: i32,
        button: u8,
        pressed: bool,
    },
    Wheel {
        x: f32,
        y: f32,
    },
    Resize {
        width: u32,
        height: u32,
    },
    /// Window focus gained (`true`) or lost (`false`).
    Focus(bool),
    Lifecycle(LifecycleEvent),
    /// The window manager / OS asked the app to quit.
    Quit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_helpers() {
        assert_eq!(
            Rect::new(1, 2, 3, 4),
            Rect {
                x: 1,
                y: 2,
                w: 3,
                h: 4
            }
        );
        let rect = Rect::centered(100, 100, 20, 10);
        assert_eq!((rect.x, rect.y), (90, 95));
    }

    #[test]
    fn rgba_consts() {
        assert_eq!(Rgba::rgb(1, 2, 3).a, 255);
        assert_eq!(Rgba::rgba(1, 2, 3, 4).a, 4);
    }
}
