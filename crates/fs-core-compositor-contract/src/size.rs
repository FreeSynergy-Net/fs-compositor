//! The size of a picture or a window: a checked constructor under a ceiling that is data, itself under a ceiling of the code.
//!
//! Pattern: Value object with a checked constructor (parse, do not validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{EngineCode, EngineRefusal, refuse};

/// The ceiling of the code: no data may raise a side above it (a floor no profile weakens).
pub const RENDER_SIZE_CODE_CEILING: u32 = 16_384;

/// The ceiling of one side, taken from data (a profile) and never above [`RENDER_SIZE_CODE_CEILING`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeCeiling(u32);

impl SizeCeiling {
    /// The ceiling `side` as data says it.
    ///
    /// # Errors
    /// [`EngineCode::SizeCeilingBad`] for 0 or a value above the ceiling of the code.
    pub fn new(side: u32) -> Result<Self, EngineRefusal> {
        if side == 0 || side > RENDER_SIZE_CODE_CEILING {
            return Err(refuse(EngineCode::SizeCeilingBad).with_number("side", u64::from(side)));
        }
        Ok(Self(side))
    }

    /// The largest side that is allowed.
    #[must_use]
    pub fn side(self) -> u32 {
        self.0
    }
}

/// A width and a height in pixels, both at least 1 and within a ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    width: u32,
    height: u32,
}

impl Size {
    /// The size `width` x `height`, checked against `ceiling`.
    ///
    /// # Errors
    /// [`EngineCode::SizeEmpty`] when a side is 0, [`EngineCode::SizeTooLarge`] when a side is above the ceiling.
    pub fn new(width: u32, height: u32, ceiling: SizeCeiling) -> Result<Self, EngineRefusal> {
        if width == 0 || height == 0 {
            return Err(refuse(EngineCode::SizeEmpty));
        }
        if width > ceiling.side() || height > ceiling.side() {
            return Err(refuse(EngineCode::SizeTooLarge)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height))
                .with_number("ceiling", u64::from(ceiling.side())));
        }
        Ok(Self { width, height })
    }

    /// The width in pixels.
    #[must_use]
    pub fn width(self) -> u32 {
        self.width
    }

    /// The height in pixels.
    #[must_use]
    pub fn height(self) -> u32 {
        self.height
    }
}
