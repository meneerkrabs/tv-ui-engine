//! Per-frame rendering counters. No text or image data.

/// What the backend did for one presented frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameWork {
    /// `text_size` calls.
    pub measures: u32,
    /// Measurements that had to shape text (not in the measure cache).
    pub shaped: u32,
    /// Text textures rendered (not in the texture cache).
    pub rendered: u32,
    /// Image decode attempts.
    pub decodes: u32,
    /// Decode attempts that failed (remembered, not retried).
    pub decode_failures: u32,
    /// Texture copies: text runs and images.
    pub copies: u32,
    /// Filled rectangles.
    pub fills: u32,
    /// Cached text textures released after the frame.
    pub evicted: u32,
    /// Microseconds spent inside renderer calls (clear, fill, copy).
    pub renderer_us: u32,
    /// The longest single renderer call, and which kind it was.
    pub slowest_us: u32,
    pub slowest: &'static str,
}

impl FrameWork {
    /// Add another frame's counts (for a per-second sum).
    pub fn add(&mut self, other: FrameWork) {
        self.measures += other.measures;
        self.shaped += other.shaped;
        self.rendered += other.rendered;
        self.decodes += other.decodes;
        self.decode_failures += other.decode_failures;
        self.copies += other.copies;
        self.fills += other.fills;
        self.evicted += other.evicted;
        self.renderer_us = self.renderer_us.saturating_add(other.renderer_us);
        if other.slowest_us > self.slowest_us {
            self.slowest_us = other.slowest_us;
            self.slowest = other.slowest;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_add_up() {
        let mut sum = FrameWork::default();
        sum.add(FrameWork {
            measures: 2,
            shaped: 1,
            copies: 5,
            ..FrameWork::default()
        });
        sum.add(FrameWork {
            measures: 3,
            fills: 4,
            evicted: 1,
            renderer_us: 70,
            slowest_us: 50,
            slowest: "fill",
            ..FrameWork::default()
        });
        sum.add(FrameWork {
            renderer_us: 30,
            slowest_us: 20,
            slowest: "copy",
            ..FrameWork::default()
        });
        assert_eq!(
            sum,
            FrameWork {
                measures: 5,
                shaped: 1,
                copies: 5,
                fills: 4,
                evicted: 1,
                renderer_us: 100,
                slowest_us: 50,
                slowest: "fill",
                ..FrameWork::default()
            }
        );
    }
}
