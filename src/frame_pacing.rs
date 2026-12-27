//! Frame pacing for the immediate-mode loop.
//!
//! With vsync the present call already waits for the display, so sleeping a
//! whole extra frame afterwards halves the frame rate (about 30 fps on a
//! 60 Hz panel). The loop sleeps only what is left of one display frame:
//! nothing when present blocked on vsync, the remainder on a headless or
//! non-vsync host so it does not spin.
use std::time::{Duration, Instant};

use crate::frame_work::FrameWork;

/// One 60 Hz display frame.
pub const FRAME: Duration = Duration::from_micros(16_667);
/// A calm interface: no input for a while, nothing animating. The wait is
/// interrupted by input, so a key press is handled at once; only timed text
/// (status lines, guide clocks) waits up to this long.
pub const CALM: Duration = Duration::from_millis(100);
/// Fully dimmed: only the slow hint changes.
pub const DIMMED: Duration = Duration::from_millis(500);
/// Pointer movement smaller than this is hand tremor, not input.
pub const POINTER_SLOP: i32 = 6;
/// How long after the last input the loop keeps 60 fps.
pub const ACTIVE: Duration = Duration::from_secs(1);

/// Use the high refresh rate only during input and motion.
pub fn frame_target(quiet: Duration, animating: bool, dimmed: bool) -> Duration {
    if animating || quiet < ACTIVE {
        FRAME
    } else if dimmed {
        DIMMED
    } else {
        CALM
    }
}

/// Whether the rest after a frame of length `target` should wait for input
/// (calm and dimmed screens) instead of sleeping. Some SDL backends wait
/// for events in 10 ms steps: a 14 ms rest became 20 ms, so navigation ran
/// at 46 fps. A 60 fps frame sleeps precisely; a key waits at most one frame.
pub fn rest_waits_for_input(target: Duration) -> bool {
    target > FRAME
}

/// How long to sleep after a frame that began at `start`, measured at `now`,
/// for a frame of length `target`.
pub fn remaining(start: Instant, now: Instant, target: Duration) -> Duration {
    target.saturating_sub(now.saturating_duration_since(start))
}

/// When the phases of one frame began: input and state updates from
/// `start`, drawing from `draw` (clearing first), the screen itself from
/// `screen`, overlays (dimming) from `overlay`, presenting from `present`,
/// done at `end`.
#[derive(Clone, Copy)]
pub struct FrameTimes {
    pub start: Instant,
    pub draw: Instant,
    pub screen: Instant,
    pub overlay: Instant,
    pub present: Instant,
    pub end: Instant,
}

/// Aggregate per-phase timings and backend counters once a second.
#[derive(Default)]
pub struct Stats {
    since: Option<Instant>,
    frames: u32,
    work: Duration,
    update: Duration,
    prepare: Duration,
    screen: Duration,
    overlay: Duration,
    present: Duration,
    backend: FrameWork,
    keys: u32,
    pointer: u32,
    jitter: u32,
}

impl Stats {
    pub fn key(&mut self) {
        self.keys += 1;
    }
    pub fn pointer(&mut self, counted: bool) {
        if counted {
            self.pointer += 1
        } else {
            self.jitter += 1
        }
    }

    /// Account one frame; once a second, the line to write.
    pub fn frame(
        &mut self,
        times: FrameTimes,
        backend: FrameWork,
        target: Duration,
        quiet: Duration,
        animating: bool,
    ) -> Option<String> {
        let since = *self.since.get_or_insert(times.start);
        self.frames += 1;
        self.work += times.end.saturating_duration_since(times.start);
        self.update += times.draw.saturating_duration_since(times.start);
        self.prepare += times.screen.saturating_duration_since(times.draw);
        self.screen += times.overlay.saturating_duration_since(times.screen);
        self.overlay += times.present.saturating_duration_since(times.overlay);
        self.present += times.end.saturating_duration_since(times.present);
        self.backend.add(backend);
        if times.end.saturating_duration_since(since) < Duration::from_secs(1) {
            return None;
        }
        let frames = self.frames.max(1);
        let ms = |total: Duration| total.as_secs_f64() * 1000.0 / f64::from(frames);
        let b = self.backend;
        let line = format!("frames={} work_ms_avg={:.1} update_ms={:.1} prepare_ms={:.1} screen_ms={:.1} overlay_ms={:.1} present_ms={:.1} \
            renderer_ms={:.1} slowest_call_ms={:.1} slowest_call={} target_ms={} quiet_s={:.1} animating={} keys={} pointer={} jitter={} \
            per_frame: measures={} shaped={} rendered={} decodes={} decode_failures={} copies={} fills={} evicted={}\n",
            self.frames, ms(self.work), ms(self.update), ms(self.prepare), ms(self.screen), ms(self.overlay), ms(self.present),
            f64::from(b.renderer_us) / 1000.0 / f64::from(frames), f64::from(b.slowest_us) / 1000.0,
            if b.slowest.is_empty() { "-" } else { b.slowest }, target.as_millis(),
            quiet.as_secs_f64(), animating, self.keys, self.pointer, self.jitter,
            b.measures / frames, b.shaped / frames, b.rendered / frames, b.decodes / frames, b.decode_failures / frames,
            b.copies / frames, b.fills / frames, b.evicted / frames);
        *self = Self {
            since: Some(times.end),
            ..Self::default()
        };
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vsync_bound_frame_does_not_sleep_another_frame() {
        let start = Instant::now();
        // present() returned at the next vblank: the frame is already full.
        assert_eq!(
            remaining(start, start + Duration::from_micros(16_700), FRAME),
            Duration::ZERO
        );
        // A slow frame never adds sleep on top.
        assert_eq!(
            remaining(start, start + Duration::from_millis(40), FRAME),
            Duration::ZERO
        );
    }

    #[test]
    fn only_input_and_motion_get_sixty_frames_a_second() {
        assert_eq!(
            frame_target(Duration::ZERO, false, false),
            FRAME,
            "just pressed"
        );
        assert_eq!(
            frame_target(Duration::from_millis(900), false, false),
            FRAME
        );
        assert_eq!(
            frame_target(Duration::from_secs(5), true, false),
            FRAME,
            "a ring still settling"
        );
        assert_eq!(
            frame_target(Duration::from_secs(5), false, false),
            CALM,
            "calm: 10 fps, woken by input"
        );
        assert_eq!(frame_target(Duration::from_secs(500), false, true), DIMMED);
        assert_eq!(
            frame_target(Duration::from_secs(500), true, true),
            FRAME,
            "the dim fade itself is motion"
        );
        let start = Instant::now();
        assert_eq!(
            remaining(start, start + Duration::from_millis(15), DIMMED),
            Duration::from_millis(485)
        );
    }

    fn times(start: Instant, update: u64, draw: u64, present: u64) -> FrameTimes {
        let draw_at = start + Duration::from_millis(update);
        // Of the drawing: a quarter clearing, half the screen, a quarter overlays.
        let screen_at = draw_at + Duration::from_millis(draw / 4);
        let overlay_at = screen_at + Duration::from_millis(draw / 2);
        let present_at = draw_at + Duration::from_millis(draw);
        FrameTimes {
            start,
            draw: draw_at,
            screen: screen_at,
            overlay: overlay_at,
            present: present_at,
            end: present_at + Duration::from_millis(present),
        }
    }

    #[test]
    fn stats_report_phases_and_backend_work_once_a_second() {
        let mut stats = Stats::default();
        let t0 = Instant::now();
        stats.key();
        stats.pointer(true);
        stats.pointer(false);
        let work = FrameWork {
            measures: 40,
            shaped: 3,
            copies: 120,
            fills: 30,
            renderer_us: 3_000,
            slowest_us: 900,
            slowest: "fill",
            ..FrameWork::default()
        };
        assert!(stats
            .frame(times(t0, 2, 8, 2), work, FRAME, Duration::ZERO, false)
            .is_none());
        let line = stats
            .frame(
                times(t0 + Duration::from_millis(990), 4, 8, 6),
                FrameWork {
                    measures: 40,
                    copies: 120,
                    fills: 30,
                    renderer_us: 1_000,
                    slowest_us: 400,
                    slowest: "text",
                    ..FrameWork::default()
                },
                CALM,
                Duration::from_secs(2),
                false,
            )
            .unwrap();
        assert_eq!(line, "frames=2 work_ms_avg=15.0 update_ms=3.0 prepare_ms=2.0 screen_ms=4.0 overlay_ms=2.0 present_ms=4.0 \
            renderer_ms=2.0 slowest_call_ms=0.9 slowest_call=fill target_ms=100 quiet_s=2.0 animating=false keys=1 pointer=1 jitter=1 \
            per_frame: measures=40 shaped=1 rendered=0 decodes=0 decode_failures=0 copies=120 fills=30 evicted=0\n");
        assert!(stats
            .frame(
                times(t0 + Duration::from_millis(1_020), 1, 1, 1),
                FrameWork::default(),
                CALM,
                Duration::ZERO,
                false
            )
            .is_none());
    }

    #[test]
    fn sixty_frames_a_second_sleep_and_calm_screens_wait_for_input() {
        assert!(
            !rest_waits_for_input(FRAME),
            "a coarse event wait would cost a third of the frames"
        );
        assert!(rest_waits_for_input(CALM) && rest_waits_for_input(DIMMED));
    }

    #[test]
    fn a_frame_without_vsync_sleeps_only_the_remainder() {
        let start = Instant::now();
        assert_eq!(
            remaining(start, start + Duration::from_millis(4), FRAME),
            FRAME - Duration::from_millis(4)
        );
        assert_eq!(remaining(start, start, FRAME), FRAME);
    }
}
