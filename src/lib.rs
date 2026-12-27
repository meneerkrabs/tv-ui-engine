//! The focus ring settles in instead of snapping.
//!
//! When focus lands on a new target its ring grows from nothing to the full
//! 6 px in 140 ms (ease-out). Geometry never changes: the ring sits exactly
//! where the static ring sits, so nothing reflows and neighbours never move.
//! A ring drawn in the previous frame keeps its start time; any ring that is
//! new this frame starts now. Outside the app loop (no frame begun, e.g. in
//! fixtures) and with "Reduced motion" every ring is drawn settled.
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Rect { x, y, w, h }
    }

    pub fn centered(cx: i32, cy: i32, w: i32, h: i32) -> Self {
        Rect {
            x: cx - w / 2,
            y: cy - h / 2,
            w,
            h,
        }
    }
}

pub mod event;
pub mod frame_pacing;
pub mod frame_work;
pub mod idle_dim;
pub mod input;
pub mod lifecycle;
pub mod render;
pub mod search_input;

/// Lay out as many equal tiles as fit, with a minimum width and no outer padding.
pub fn tile(index: u32, width: i32, min_width: i32, height: i32, gap: i32) -> Option<Rect> {
    if min_width <= 0 || width < min_width || height <= 0 || gap < 0 {
        return None;
    }
    let (w, m, h, g, i) = (
        i64::from(width),
        i64::from(min_width),
        i64::from(height),
        i64::from(gap),
        i64::from(index),
    );
    let columns = (w + g) / (m + g);
    let stride = (w + g) / columns;
    let y = i32::try_from((i / columns).checked_mul(h + g)?).ok()?;
    y.checked_add(height)?;
    Some(Rect::new(
        ((i % columns) * stride) as i32,
        y,
        (stride - g) as i32,
        height,
    ))
}
#[test]
fn wraps() {
    assert_eq!(
        tile(3, 320, 100, 120, 10),
        Some(Rect::new(0, 130, 100, 120))
    );
    assert_eq!(tile(0, 20, 100, 120, 10), None);
}

pub const SETTLE: Duration = Duration::from_millis(140);
/// Full ring width in px, the static ring's width.
pub const RING: i32 = 6;

type Key = (i32, i32, i32, i32);

#[derive(Default)]
struct Frames {
    now: Option<Instant>,
    reduced: bool,
    /// A ring drawn this frame is still settling.
    animating: bool,
    current: HashMap<Key, Instant>,
    previous: HashMap<Key, Instant>,
}

thread_local! {
    static FRAMES: RefCell<Frames> = RefCell::new(Frames::default());
}

/// Start drawing a frame at `now`.
pub fn begin_frame(now: Instant, reduced: bool) {
    FRAMES.with(|frames| {
        let frames = &mut *frames.borrow_mut();
        std::mem::swap(&mut frames.previous, &mut frames.current);
        frames.current.clear();
        frames.now = Some(now);
        frames.reduced = reduced;
        frames.animating = false;
    });
}

/// Whether any ring drawn this frame is still settling (the loop keeps
/// 60 fps for it).
pub fn animating() -> bool {
    FRAMES.with(|frames| frames.borrow().animating)
}

/// Eased progress for the ring around `target`: 0 = just focused, 1 = settled.
pub fn settle(target: Rect) -> f32 {
    FRAMES.with(|frames| {
        let frames = &mut *frames.borrow_mut();
        let Some(now) = frames.now else { return 1.0 };
        if frames.reduced {
            return 1.0;
        }
        let key = (target.x, target.y, target.w, target.h);
        let start = frames
            .previous
            .get(&key)
            .or_else(|| frames.current.get(&key))
            .copied()
            .unwrap_or(now);
        frames.current.insert(key, start);
        let progress = eased(now.saturating_duration_since(start));
        if progress < 1.0 {
            frames.animating = true;
        }
        progress
    })
}

/// Ease-out cubic over [`SETTLE`].
pub fn eased(elapsed: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / SETTLE.as_secs_f32()).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Ring width in px for a settle progress.
pub fn ring_width(progress: f32) -> i32 {
    (RING as f32 * progress.clamp(0.0, 1.0)).round() as i32
}

#[cfg(test)]
pub fn reset_for_test() {
    FRAMES.with(|frames| *frames.borrow_mut() = Frames::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32) -> Rect {
        Rect::new(x, 200, 204, 306)
    }

    #[test]
    fn without_a_running_loop_every_ring_is_settled() {
        reset_for_test();
        assert_eq!(settle(rect(96)), 1.0);
        assert_eq!(ring_width(settle(rect(96))), RING);
    }

    #[test]
    fn a_new_focus_grows_in_and_an_unchanged_one_keeps_its_start() {
        reset_for_test();
        let t0 = Instant::now();
        begin_frame(t0, false);
        assert_eq!(ring_width(settle(rect(96))), 0, "just focused: no ring yet");
        begin_frame(t0 + Duration::from_millis(70), false);
        let half = settle(rect(96));
        assert!(
            half > 0.8 && half < 0.95,
            "ease-out is past half way at half time: {half}"
        );
        assert!(animating(), "a settling ring keeps the loop at 60 fps");
        begin_frame(t0 + SETTLE, false);
        assert_eq!(settle(rect(96)), 1.0);
        assert!(!animating(), "settled: the loop may calm down");
        // Focus moves: the new card starts over, the old ring is gone.
        begin_frame(t0 + SETTLE + Duration::from_millis(16), false);
        assert_eq!(ring_width(settle(rect(350))), 0);
        begin_frame(t0 + SETTLE + Duration::from_millis(32), false);
        assert!(settle(rect(350)) < 1.0);
        reset_for_test();
    }

    #[test]
    fn reduced_motion_draws_the_static_ring() {
        reset_for_test();
        begin_frame(Instant::now(), true);
        assert_eq!(settle(rect(96)), 1.0);
        reset_for_test();
    }

    #[test]
    fn two_rings_in_one_frame_do_not_restart_each_other() {
        reset_for_test();
        let t0 = Instant::now();
        for frame in 0..10u64 {
            begin_frame(t0 + Duration::from_millis(frame * 16), false);
            let _ = settle(rect(96));
            let _ = settle(Rect::new(1200, 300, 300, 64));
        }
        begin_frame(t0 + Duration::from_millis(160), false);
        assert_eq!(settle(rect(96)), 1.0);
        assert_eq!(settle(Rect::new(1200, 300, 300, 64)), 1.0);
        reset_for_test();
    }
}
