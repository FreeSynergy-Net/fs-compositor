//! The answer of `render`: bytes first, in a format that is a field (a later shared-memory handle is a new word).
//!
//! Pattern: Value object.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::size::Size;

/// The format of the bytes of a picture.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PictureFormat {
    /// JPEG XL, the picture standard of the family (the default).
    #[default]
    JpegXl,
    /// PNG, for golden pictures that tests compare byte by byte.
    Png,
}

/// A picture drawn off screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// How `bytes` are encoded.
    pub format: PictureFormat,
    /// The size the picture was drawn at.
    pub size: Size,
    /// The encoded picture.
    pub bytes: Vec<u8>,
}
