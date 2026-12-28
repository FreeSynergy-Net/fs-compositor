//! The rows of an area: places stacked top to bottom. A place with a fixed height (a one-line block, or a frame of such places) takes that
//! height; every other place is a `fill` part and shares the rest equally, so a short list never leaves a gap above the status line. The
//! heights come from the pure `layout::flow::heights` (one place per line); the last `fill` part takes the remainder of the division.
//!
//! Pattern: Adapter between the compose rectangles and the pure layout functions (no state).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::build::Build;
use super::layout::Rect;
use crate::description::{FramePlace, Place, PlaceContent, PlaceFrame};
use crate::layout::fit::Fit;
use crate::layout::flow::{self, Line};

/// A pixel count as a layout number (areas are bounded by the size ceiling, far below 2^24).
pub(super) fn to_float(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// A layout number as a pixel count, rounded down; negative and non-finite numbers are 0.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped to the range of u32 first
pub(super) fn to_pixels(value: f32) -> u32 {
    if value.is_finite() {
        value.clamp(0.0, 16_777_216.0).floor() as u32
    } else {
        0
    }
}

fn row_fit(fixed: Option<u32>) -> Fit {
    let height = fixed.map_or(0.0, to_float);
    Fit {
        min: 0.0,
        width: 0.0,
        max: f32::INFINITY,
        grow: 0.0,
        min_h: height,
        height,
        fill: fixed.is_none(),
        reflow_2d: false,
    }
}

/// Stacks rectangles top to bottom in `area`: a `Some` height is fixed (never more than what is left), a `None` fills.
pub(super) fn stack(area: Rect, fixed: &[Option<u32>]) -> Vec<Rect> {
    let fits: Vec<Fit> = fixed.iter().map(|height| row_fit(*height)).collect();
    let lines: Vec<Line> = (0..fixed.len())
        .map(|first| Line {
            first,
            widths: vec![to_float(area.width)],
            offset: 0.0,
        })
        .collect();
    let (heights, _scrolls) = flow::heights(to_float(area.height), &lines, &fits);
    let last_fill = fixed.iter().rposition(Option::is_none);
    let mut left = area.height;
    let mut sizes: Vec<u32> = heights
        .iter()
        .map(|wished| {
            let height = to_pixels(*wished).min(left);
            left -= height;
            height
        })
        .collect();
    // The remainder of the division goes to the last part that fills, so nothing is left over.
    if let Some(index) = last_fill {
        sizes[index] += left;
    }
    let mut y = area.y;
    sizes
        .into_iter()
        .map(|height| {
            let at = Rect { y, height, ..area };
            y = y.saturating_add(i32::try_from(height).unwrap_or(i32::MAX));
            at
        })
        .collect()
}

impl Build<'_> {
    /// The fixed height of each place, `None` for a place that fills.
    pub(super) fn fixed_heights(&self, places: &[Place]) -> Vec<Option<u32>> {
        places.iter().map(|place| self.own_height(place)).collect()
    }

    /// The height of a place when it has one of its own: a one-line block without a source has the height of a line; a side-by-side frame
    /// whose parts all have a height is as high as its highest part, a `direction = rows` frame as the sum of its parts. Tabs and flow fill.
    pub(super) fn own_height(&self, place: &Place) -> Option<u32> {
        match &place.content {
            PlaceContent::Block(block)
                if block.source.is_none() && self.settings.line_blocks.contains(&block.block) =>
            {
                Some(self.settings.line_height)
            }
            PlaceContent::Block(_) => None,
            PlaceContent::Frame(frame) => self.frame_height(frame),
        }
    }

    fn frame_height(&self, frame: &FramePlace) -> Option<u32> {
        if frame.frame != PlaceFrame::Split || frame.children.is_empty() {
            return None;
        }
        let heights: Option<Vec<u32>> = frame
            .children
            .iter()
            .map(|child| self.own_height(child))
            .collect();
        let heights = heights?;
        let rows = frame
            .set
            .iter()
            .any(|s| s.name.as_str() == "direction" && s.value.as_str() == "rows");
        if rows {
            Some(heights.iter().fold(0, |sum, h| sum.saturating_add(*h)))
        } else {
            heights.into_iter().max()
        }
    }
}
