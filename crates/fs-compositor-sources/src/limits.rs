//! The bounds of one connection. Values are data of the host (a profile); the code ships a default and a ceiling no data may exceed.
//!
//! Pattern: Value object with a checked constructor (stricter yes, weaker never).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SourcesCode, SourcesRefusal};
use std::time::Duration;

/// The ceiling of the idle-drop bound in the code (K1): data may set it lower, never above. One hour.
pub const IDLE_DROP_CODE_CEILING: Duration = Duration::from_secs(3600);

/// The ceiling of the page size in the code (K1): data may set it lower, never above. 16 MiB.
pub const MAX_PAGE_BYTES_CODE_CEILING: u32 = 16 * 1024 * 1024;

/// The ceiling of the page count of one form in the code (K1): data may set it lower, never above.
pub const MAX_PAGES_CODE_CEILING: u32 = 1024;

/// The bounds of one connection: how much one answer may hold and how long a connection without a beat is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    max_page_bytes: u32,
    max_pages: u32,
    idle_drop: Duration,
}

impl Limits {
    /// Limits from data. `idle_drop` is the time after which a connection whose beat stopped is dropped.
    ///
    /// # Errors
    /// `limits-bad` (with `field`, `value`, `ceiling`) when a bound is 0 or a bound is above its code ceiling ([`MAX_PAGE_BYTES_CODE_CEILING`], [`MAX_PAGES_CODE_CEILING`], [`IDLE_DROP_CODE_CEILING`]).
    pub fn new(
        max_page_bytes: u32,
        max_pages: u32,
        idle_drop: Duration,
    ) -> Result<Self, SourcesRefusal> {
        let bad = |field: &str, value: u64, ceiling: u64| {
            Err(SourcesRefusal::new(SourcesCode::LimitsBad)
                .with_text("field", field)
                .with_number("value", value)
                .with_number("ceiling", ceiling))
        };
        let ceiling = IDLE_DROP_CODE_CEILING.as_secs();
        if max_page_bytes == 0 || max_page_bytes > MAX_PAGE_BYTES_CODE_CEILING {
            return bad(
                "max-page-bytes",
                u64::from(max_page_bytes),
                u64::from(MAX_PAGE_BYTES_CODE_CEILING),
            );
        }
        if max_pages == 0 || max_pages > MAX_PAGES_CODE_CEILING {
            return bad(
                "max-pages",
                u64::from(max_pages),
                u64::from(MAX_PAGES_CODE_CEILING),
            );
        }
        if idle_drop.is_zero() || idle_drop > IDLE_DROP_CODE_CEILING {
            return bad("idle-drop", idle_drop.as_secs(), ceiling);
        }
        Ok(Self {
            max_page_bytes,
            max_pages,
            idle_drop,
        })
    }

    /// The most bytes one page may hold.
    #[must_use]
    pub const fn max_page_bytes(&self) -> u32 {
        self.max_page_bytes
    }

    /// The most pages one form may have.
    #[must_use]
    pub const fn max_pages(&self) -> u32 {
        self.max_pages
    }

    /// The time after which a connection without a beat is dropped.
    #[must_use]
    pub const fn idle_drop(&self) -> Duration {
        self.idle_drop
    }
}
