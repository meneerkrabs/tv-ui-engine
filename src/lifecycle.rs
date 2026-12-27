//! Application lifecycle state machine.
//!
//! The webOS system manager expects a native app to
//!   * keep its state when it is backgrounded,
//!   * come back without re-initialising,
//!   * and exit cleanly when it is terminated or the user presses Back at the
//!     root screen.
//!
//! SDL delivers the OS signals as application/window events; this type turns
//! them into a small, testable state machine that the app loop can poll after
//! each event. No SDL types are involved.

use crate::event::{Event, LifecycleEvent};

/// Coarse application state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    /// Visible and interactive.
    Foreground,
    /// Backgrounded by the OS (still resident, may not get CPU).
    Background,
    /// The OS asked us to terminate.
    Terminating,
}

/// Something the app loop should act on after feeding an event in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    /// App came back to the foreground: resume rendering/playback.
    Resumed,
    /// App went to the background: pause rendering/playback, keep state.
    Suspended,
    /// Free memory (drop caches, thumbnails, decoded images).
    LowMemory,
    /// Flush state and exit as soon as possible.
    ExitRequested,
}

/// Lifecycle tracker. Feed it every [`Event`]; act on the returned transition.
#[derive(Debug, Clone)]
pub struct Lifecycle {
    state: LifecycleState,
    exit_requested: bool,
}

impl Default for Lifecycle {
    fn default() -> Self {
        Lifecycle {
            state: LifecycleState::Foreground,
            exit_requested: false,
        }
    }
}

impl Lifecycle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> LifecycleState {
        self.state
    }

    pub fn should_exit(&self) -> bool {
        self.exit_requested
    }

    /// Feed an event; returns the transition it caused, if any.
    pub fn handle(&mut self, event: &Event) -> Option<Transition> {
        match event {
            Event::Quit => {
                self.exit_requested = true;
                self.state = LifecycleState::Terminating;
                Some(Transition::ExitRequested)
            }
            Event::Lifecycle(LifecycleEvent::Terminating) => {
                self.exit_requested = true;
                self.state = LifecycleState::Terminating;
                Some(Transition::ExitRequested)
            }
            Event::Lifecycle(LifecycleEvent::LowMemory) => Some(Transition::LowMemory),
            Event::Lifecycle(
                LifecycleEvent::WillEnterBackground | LifecycleEvent::DidEnterBackground,
            ) => {
                if self.state == LifecycleState::Foreground {
                    self.state = LifecycleState::Background;
                    Some(Transition::Suspended)
                } else {
                    None
                }
            }
            Event::Lifecycle(
                LifecycleEvent::WillEnterForeground | LifecycleEvent::DidEnterForeground,
            ) => {
                if self.state == LifecycleState::Background {
                    self.state = LifecycleState::Foreground;
                    Some(Transition::Resumed)
                } else {
                    None
                }
            }
            // Window focus loss is not a lifecycle change on webOS (the app can
            // lose focus to an overlay and keep playing), so it maps to nothing.
            Event::Focus(_) => None,
            _ => None,
        }
    }

    /// Ask the app to exit (Back at the root screen, menu action). The app loop
    /// stops on the next iteration; the platform layer does not kill the
    /// process itself.
    pub fn request_exit(&mut self) {
        self.exit_requested = true;
        self.state = LifecycleState::Terminating;
    }

    /// Reset after a resume so a second background cycle reports again.
    pub fn reset(&mut self) {
        self.state = LifecycleState::Foreground;
        self.exit_requested = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(lifecycle: &mut Lifecycle, event: LifecycleEvent) -> Option<Transition> {
        lifecycle.handle(&Event::Lifecycle(event))
    }

    #[test]
    fn starts_in_foreground() {
        let lifecycle = Lifecycle::new();
        assert_eq!(lifecycle.state(), LifecycleState::Foreground);
        assert!(!lifecycle.should_exit());
    }

    #[test]
    fn background_and_resume_are_idempotent() {
        let mut lifecycle = Lifecycle::new();
        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::WillEnterBackground),
            Some(Transition::Suspended)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Background);
        // A second background signal does not re-suspend.
        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::DidEnterBackground),
            None
        );

        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::DidEnterForeground),
            Some(Transition::Resumed)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Foreground);
        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::WillEnterForeground),
            None
        );
    }

    #[test]
    fn terminate_and_quit_exit() {
        let mut lifecycle = Lifecycle::new();
        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::Terminating),
            Some(Transition::ExitRequested)
        );
        assert!(lifecycle.should_exit());

        let mut lifecycle = Lifecycle::new();
        assert_eq!(
            lifecycle.handle(&Event::Quit),
            Some(Transition::ExitRequested)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Terminating);
    }

    #[test]
    fn low_memory_does_not_change_state() {
        let mut lifecycle = Lifecycle::new();
        assert_eq!(
            feed(&mut lifecycle, LifecycleEvent::LowMemory),
            Some(Transition::LowMemory)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Foreground);
        assert!(!lifecycle.should_exit());
    }

    #[test]
    fn focus_and_keys_are_not_lifecycle() {
        let mut lifecycle = Lifecycle::new();
        assert_eq!(lifecycle.handle(&Event::Focus(false)), None);
        assert_eq!(lifecycle.state(), LifecycleState::Foreground);
    }

    #[test]
    fn explicit_exit_and_reset() {
        let mut lifecycle = Lifecycle::new();
        lifecycle.request_exit();
        assert!(lifecycle.should_exit());
        lifecycle.reset();
        assert!(!lifecycle.should_exit());
        assert_eq!(lifecycle.state(), LifecycleState::Foreground);
    }
}
