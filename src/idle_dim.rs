//! OLED care: after a quiet spell outside playing video the interface fades
//! to a dark layer with one small, moving hint. The first key (or pointer
//! click) only wakes the screen; nothing underneath is activated, and the
//! interface comes back exactly as it was.
use std::time::{Duration, Instant};

/// Fade-in once the quiet spell is over.
pub const FADE: Duration = Duration::from_millis(800);
/// Darkest overlay: about 85% black.
pub const MAX_ALPHA: u8 = 216;
/// The hint moves on after this long, so no pixel stays lit.
pub const HINT_STEP: Duration = Duration::from_secs(20);

pub struct IdleDim {
    last_input: Instant,
    dimmed: bool,
}

impl IdleDim {
    pub fn new(now: Instant) -> Self {
        Self {
            last_input: now,
            dimmed: false,
        }
    }

    /// Any input at `now`. True when the input only woke the screen and
    /// must not reach the interface.
    pub fn input(&mut self, now: Instant) -> bool {
        let woke = self.dimmed;
        self.dimmed = false;
        self.last_input = now;
        woke
    }

    /// Time since the last input (playing video counts as input).
    pub fn quiet_for(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.last_input)
    }

    /// Overlay alpha for this frame. `after` is the quiet spell (`None` =
    /// switched off). Playing video never dims and restarts the spell.
    pub fn alpha(
        &mut self,
        now: Instant,
        after: Option<Duration>,
        video_playing: bool,
        reduced: bool,
    ) -> u8 {
        let Some(after) = after else {
            self.dimmed = false;
            return 0;
        };
        if video_playing {
            self.last_input = now;
            self.dimmed = false;
            return 0;
        }
        let quiet = now.saturating_duration_since(self.last_input);
        if quiet < after {
            self.dimmed = false;
            return 0;
        }
        self.dimmed = true;
        if reduced {
            return MAX_ALPHA;
        }
        let t = ((quiet - after).as_secs_f32() / FADE.as_secs_f32()).clamp(0.0, 1.0);
        ((MAX_ALPHA as f32 * t).round() as u8).max(1)
    }

    /// Top-left of the wake hint: one of several spots inside the safe area,
    /// moving every [`HINT_STEP`] while dimmed.
    pub fn hint_position(&self, now: Instant, after: Duration) -> (i32, i32) {
        const SPOTS: [(i32, i32); 6] = [
            (160, 160),
            (1180, 300),
            (420, 820),
            (1320, 760),
            (760, 420),
            (220, 560),
        ];
        let dimmed_for = now
            .saturating_duration_since(self.last_input)
            .saturating_sub(after);
        let step = (dimmed_for.as_secs() / HINT_STEP.as_secs()) as usize;
        SPOTS[step % SPOTS.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AFTER: Option<Duration> = Some(Duration::from_secs(180));

    #[test]
    fn it_dims_only_after_the_quiet_spell_and_fades_in() {
        let t0 = Instant::now();
        let mut dim = IdleDim::new(t0);
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(179), AFTER, false, false),
            0
        );
        let start = dim.alpha(t0 + Duration::from_secs(180), AFTER, false, false);
        assert!(start > 0 && start < 20, "fade starts low: {start}");
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(181), AFTER, false, false),
            MAX_ALPHA
        );
    }

    #[test]
    fn the_first_input_only_wakes_and_later_input_passes_through() {
        let t0 = Instant::now();
        let mut dim = IdleDim::new(t0);
        assert!(
            !dim.input(t0 + Duration::from_secs(10)),
            "not dimmed: the key passes"
        );
        dim.alpha(t0 + Duration::from_secs(400), AFTER, false, false);
        assert!(
            dim.input(t0 + Duration::from_secs(401)),
            "dimmed: the key only wakes"
        );
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(402), AFTER, false, false),
            0
        );
        assert!(!dim.input(t0 + Duration::from_secs(403)));
    }

    #[test]
    fn playing_video_and_switching_off_never_dim() {
        let t0 = Instant::now();
        let mut dim = IdleDim::new(t0);
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(900), AFTER, true, false),
            0
        );
        // The spell restarts when the video stops.
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(1000), AFTER, false, false),
            0
        );
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(5000), None, false, false),
            0
        );
        assert!(!dim.input(t0 + Duration::from_secs(5001)));
    }

    #[test]
    fn reduced_motion_dims_without_a_fade_and_the_hint_moves() {
        let t0 = Instant::now();
        let mut dim = IdleDim::new(t0);
        assert_eq!(
            dim.alpha(t0 + Duration::from_secs(180), AFTER, false, true),
            MAX_ALPHA
        );
        let after = AFTER.unwrap();
        let first = dim.hint_position(t0 + after, after);
        let later = dim.hint_position(t0 + after + HINT_STEP, after);
        assert_ne!(first, later);
    }
}
