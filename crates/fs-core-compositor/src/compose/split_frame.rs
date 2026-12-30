//! The frame `split` at compose: its parts side by side or stacked. Settings of the frame: `axis` (`row` puts the parts side by side
//! from left to right, the default; `column` stacks them top to bottom) and `sizes` (space separated positive whole numbers, one per
//! part: the shares of the area along the axis relative to their sum; the last part takes the remainder of the integer division, so
//! nothing is left over). Without `sizes` the shares are equal; on the column axis the parts with a height of their own keep it (see
//! `rows`). Any other axis word, a count of sizes that differs from the count of parts, and a size that is zero or no number refuse
//! `text-bad`.
//!
//! Pattern: Adapter between the description and the pure layout (settings in, rectangles out; no state).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::build::Build;
use super::layout::Rect;
use super::pointer::{Divider, DividerKind};
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use crate::description::{ElementId, FramePlace, Setting};

fn find<'a>(set: &'a [Setting], name: &str) -> Option<&'a str> {
    set.iter()
        .find(|s| s.name.as_str() == name)
        .map(|s| s.value.as_str())
}

/// Whether the parts of the frame are stacked top to bottom (axis `column`); any other value counts as the row axis here, the bad
/// words are refused when the frame is composed.
pub(super) fn is_column(set: &[Setting]) -> bool {
    find(set, "axis") == Some("column")
}

fn along_x(set: &[Setting]) -> Result<bool, ComposeRefusal> {
    match find(set, "axis") {
        None | Some("row") => Ok(true),
        Some("column") => Ok(false),
        Some(_) => Err(refuse(ComposeCode::TextBad, "what", "axis")),
    }
}

/// The sizes of the parts, `None` when the setting is absent.
fn sizes(set: &[Setting], count: usize) -> Result<Option<Vec<u32>>, ComposeRefusal> {
    let Some(text) = find(set, "sizes") else {
        return Ok(None);
    };
    let bad = || refuse(ComposeCode::TextBad, "what", "sizes");
    let parsed = text
        .split_whitespace()
        .map(|word| word.parse::<u32>().ok().filter(|n| *n > 0))
        .collect::<Option<Vec<u32>>>()
        .ok_or_else(bad)?;
    if parsed.len() != count
        || parsed.iter().map(|n| u64::from(*n)).sum::<u64>() > u64::from(u32::MAX)
    {
        return Err(bad());
    }
    Ok(Some(parsed))
}

/// Shares `area` along one axis by `sizes`; the last part takes the remainder.
fn by_sizes(area: Rect, sizes: &[u32], along_x: bool) -> Vec<Rect> {
    let total = if along_x { area.width } else { area.height };
    let sum: u64 = sizes.iter().map(|n| u64::from(*n)).sum();
    let mut start = 0_u32;
    sizes
        .iter()
        .enumerate()
        .map(|(index, size)| {
            let length = if index + 1 == sizes.len() {
                total - start
            } else {
                u32::try_from(u64::from(total) * u64::from(*size) / sum).unwrap_or(total)
            };
            let offset = i32::try_from(start).unwrap_or(i32::MAX);
            start += length;
            if along_x {
                Rect {
                    x: area.x + offset,
                    width: length,
                    ..area
                }
            } else {
                Rect {
                    y: area.y + offset,
                    height: length,
                    ..area
                }
            }
        })
        .collect()
}

impl Build<'_> {
    /// The rectangle of each part of a `split` frame inside `area`, in the order of the parts. A person who moved a divider has the lengths of
    /// the parts in the window-local state of the frame (`element`): they win over the setting `sizes`. The dividers between the parts are
    /// noted, so that a pointer can hold them.
    pub(super) fn split_areas(
        &mut self,
        element: &ElementId,
        frame: &FramePlace,
        area: Rect,
    ) -> Result<Vec<Rect>, ComposeRefusal> {
        let along_x = along_x(&frame.set)?;
        let count = frame.children.len();
        let moved = self
            .menu
            .split
            .get(element)
            .filter(|lengths| lengths.len() == count && lengths.iter().all(|n| *n > 0));
        let rects = match (moved, sizes(&frame.set, count)?) {
            (Some(lengths), _) => by_sizes(area, lengths, along_x),
            (None, Some(sizes)) => by_sizes(area, &sizes, along_x),
            (None, None) if along_x => area.share(count, true),
            (None, None) => super::rows::stack(area, &self.fixed_heights(&frame.children)),
        };
        self.note_dividers(element, &rects, along_x, area);
        Ok(rects)
    }

    /// Notes the divider after each part but the last, with the lengths of all parts, for a pointer to hold.
    fn note_dividers(&mut self, element: &ElementId, rects: &[Rect], along_x: bool, area: Rect) {
        let length = |rect: &Rect| if along_x { rect.width } else { rect.height };
        let begin = |rect: &Rect| if along_x { rect.x } else { rect.y };
        let lengths: Vec<u32> = rects.iter().map(length).collect();
        if rects.len() < 2 || lengths.contains(&0) {
            return;
        }
        let least = if along_x {
            self.settings.part_min_width
        } else {
            self.settings.item_height
        };
        let cross = if along_x {
            (area.y, area.height)
        } else {
            (area.x, area.width)
        };
        for index in 0..rects.len() - 1 {
            self.dividers.push(Divider {
                kind: DividerKind::Split {
                    place: element.clone(),
                    index,
                    lengths: lengths.clone(),
                    first: begin(&rects[0]),
                },
                along_x,
                line: begin(&rects[index + 1]),
                cross,
                least,
            });
        }
    }
}
