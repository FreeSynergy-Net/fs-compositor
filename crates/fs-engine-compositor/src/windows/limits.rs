//! The limits of the window table as data under ceilings of the code: how large a side may be, how many events a subject's ring keeps,
//! how many open windows a subject may have, how many subjects keep a ring and how long a subject without windows stays before its ring is dropped.
//!
//! Pattern: Value object with clamping builders (data may tighten or loosen inside the code ceilings, never beyond).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::time::Duration;

use fs_engine_compositor_contract::{EVENT_RING_MINIMUM, RENDER_SIZE_CODE_CEILING, SizeCeiling};
use fs_engine_compositor_sources::Limits;

/// The most events one subject's ring may keep (a floor of the code that no data raises).
pub const RING_CODE_CEILING: usize = 4096;
/// The most subjects whose rings are kept as data at the same time (a floor of the code that no data raises).
pub const SUBJECTS_CODE_CEILING: usize = 256;
/// The most open windows one subject may have (a floor of the code that no data raises).
pub const WINDOWS_CODE_CEILING: usize = 1024;
/// The shortest quiet time: a ring is never dropped sooner than this after its subject's last word.
pub const QUIET_TIME_CODE_FLOOR: Duration = Duration::from_secs(1);

/// The limits of one table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompositorLimits {
    ceiling: SizeCeiling,
    ring_size: usize,
    subjects: usize,
    quiet_time: Duration,
    window_width: u32,
    window_height: u32,
    windows: usize,
    source_limits: Limits,
}

impl CompositorLimits {
    /// The defaults as data: the code ceiling for sizes, a ring of [`EVENT_RING_MINIMUM`] events, 64 subjects, 5 minutes quiet.
    ///
    /// # Panics
    /// Never: the code ceiling is a valid ceiling.
    #[must_use]
    pub fn standard() -> Self {
        Self {
            ceiling: SizeCeiling::new(RENDER_SIZE_CODE_CEILING).expect("the code ceiling is valid"),
            ring_size: EVENT_RING_MINIMUM,
            subjects: 64,
            quiet_time: Duration::from_secs(300),
            window_width: 800,
            window_height: 600,
            windows: 64,
            source_limits: Limits::new(1 << 20, 64, Duration::from_secs(60))
                .expect("the default limits are valid"),
        }
    }

    /// With a lower ceiling for the side of a window or a picture.
    #[must_use]
    pub fn with_ceiling(mut self, ceiling: SizeCeiling) -> Self {
        self.ceiling = ceiling;
        self
    }

    /// With a ring of `size` events, at least [`EVENT_RING_MINIMUM`] and at most [`RING_CODE_CEILING`].
    #[must_use]
    pub fn with_ring(mut self, size: usize) -> Self {
        self.ring_size = size.clamp(EVENT_RING_MINIMUM, RING_CODE_CEILING);
        self
    }

    /// With room for `count` subjects, at least 1 and at most [`SUBJECTS_CODE_CEILING`].
    #[must_use]
    pub fn with_subjects(mut self, count: usize) -> Self {
        self.subjects = count.clamp(1, SUBJECTS_CODE_CEILING);
        self
    }

    /// With at most `count` open windows per subject, at least 1 and at most [`WINDOWS_CODE_CEILING`].
    #[must_use]
    pub fn with_windows(mut self, count: usize) -> Self {
        self.windows = count.clamp(1, WINDOWS_CODE_CEILING);
        self
    }

    /// With the bounds of a read connection to a module (`fs-engine-compositor-sources`).
    #[must_use]
    pub fn with_source_limits(mut self, limits: Limits) -> Self {
        self.source_limits = limits;
        self
    }

    /// The bounds of a read connection to a module.
    #[must_use]
    pub fn source_limits(&self) -> &Limits {
        &self.source_limits
    }

    /// With the quiet time after which the ring of a subject without windows is dropped (at least [`QUIET_TIME_CODE_FLOOR`]).
    #[must_use]
    pub fn with_quiet_time(mut self, quiet_time: Duration) -> Self {
        self.quiet_time = quiet_time.max(QUIET_TIME_CODE_FLOOR);
        self
    }

    /// With the size a fresh window gets when it asks for none (cut to the ceiling when larger; a side of 0 becomes 1).
    #[must_use]
    pub fn with_default_window(mut self, width: u32, height: u32) -> Self {
        self.window_width = width.max(1);
        self.window_height = height.max(1);
        self
    }

    /// The size of a fresh window that asks for none, cut to the ceiling: `(width, height)`.
    #[must_use]
    pub fn default_window(&self) -> (u32, u32) {
        let side = self.ceiling.side();
        (self.window_width.min(side), self.window_height.min(side))
    }

    /// The ceiling for the side of a window or a picture.
    #[must_use]
    pub fn ceiling(&self) -> SizeCeiling {
        self.ceiling
    }

    /// The number of events one ring keeps.
    #[must_use]
    pub fn ring_size(&self) -> usize {
        self.ring_size
    }

    /// The number of subjects whose rings are kept.
    #[must_use]
    pub fn subjects(&self) -> usize {
        self.subjects
    }

    /// The most open windows one subject may have.
    #[must_use]
    pub fn windows(&self) -> usize {
        self.windows
    }

    /// The quiet time before a ring without windows is dropped.
    #[must_use]
    pub fn quiet_time(&self) -> Duration {
        self.quiet_time
    }
}

impl Default for CompositorLimits {
    fn default() -> Self {
        Self::standard()
    }
}
