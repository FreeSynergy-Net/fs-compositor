//! The frame `flow` at compose: the parts of the frame in reading order, laid in lines by the pure `layout::flow::lines` and `heights`.
//! Settings of the frame: `gap` (lpx between two parts of a line, default 0) and `justify` (`start`, `center` or `end`, default `center`).
//! Settings of a part, all optional: `min-width`, `width`, `max-width` (lpx), `grow` (a number) and `height` (lpx or `fill`). A part
//! without them has the block defaults of the compose settings; a one-line block has the height of a line, every other part fills its
//! line. Parts shrink to their smallest width before they wrap. A setting that is not a number (or a known word) refuses `text-bad`.
//!
//! Pattern: Adapter between the description and the pure layout functions (settings in, rectangles out; no state).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::build::Build;
use super::layout::Rect;
use super::note::{ComposeNote, NoteCode};
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::rows::{to_float, to_pixels};
use crate::description::{FramePlace, Place, PlaceContent, Setting};
use crate::layout::fit::{self, Fit, FitNote, Len, SizeSpec};
use crate::layout::flow::{self, FlowItem, FlowOpts, Justify};

fn find<'a>(set: &'a [Setting], name: &str) -> Option<&'a str> {
    set.iter()
        .find(|s| s.name.as_str() == name)
        .map(|s| s.value.as_str())
}

fn number(set: &[Setting], name: &str) -> Result<Option<f32>, ComposeRefusal> {
    find(set, name).map_or(Ok(None), |text| {
        text.parse::<f32>()
            .ok()
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(Some)
            .ok_or_else(|| refuse(ComposeCode::TextBad, "what", name))
    })
}

fn length(set: &[Setting], name: &str) -> Result<Option<Len>, ComposeRefusal> {
    if find(set, name) == Some("fill") && name == "height" {
        return Ok(Some(Len::Fill));
    }
    Ok(number(set, name)?.map(Len::Lpx))
}

/// The setting a finding of the merge is about.
fn setting_of(note: FitNote) -> &'static str {
    match note {
        FitNote::LayoutWiderThanContract { key } => key,
        FitNote::PersonClamped => "width",
        // The upper bound is the one raised to the lower bound.
        _ => "max-width",
    }
}

fn options(set: &[Setting]) -> Result<FlowOpts, ComposeRefusal> {
    let justify = match find(set, "justify") {
        None | Some("center") => Justify::Center,
        Some("start") => Justify::Start,
        Some("end") => Justify::End,
        Some(_) => return Err(refuse(ComposeCode::TextBad, "what", "justify")),
    };
    Ok(FlowOpts {
        gap: number(set, "gap")?.unwrap_or(0.0),
        justify,
    })
}

impl Build<'_> {
    /// The sizes of one part: the block defaults of the settings, narrowed by the statements of the part. Every clamp is a note that
    /// names the part and the setting.
    fn part_fit(&mut self, part: &Place) -> Result<Fit, ComposeRefusal> {
        let set = match &part.content {
            PlaceContent::Block(block) => block.set.as_slice(),
            PlaceContent::Frame(frame) => frame.set.as_slice(),
        };
        let layout = SizeSpec {
            min: length(set, "min-width")?,
            width: length(set, "width")?,
            max: length(set, "max-width")?,
            grow: number(set, "grow")?,
            min_h: length(set, "min-height")?,
            height: length(set, "height")?,
        };
        let contract = SizeSpec {
            min: Some(Len::Lpx(to_float(self.settings.part_min_width))),
            width: Some(Len::Lpx(to_float(self.settings.part_width))),
            height: Some(
                self.own_height(part)
                    .map_or(Len::Fill, |height| Len::Lpx(to_float(height))),
            ),
            ..SizeSpec::default()
        };
        let (fit, found) = fit::merge(&contract, &layout, &SizeSpec::default(), 0.0, 1.0);
        for note in found {
            self.notes.push(
                ComposeNote::new(NoteCode::SizeClamped, part.element.clone())
                    .with_setting(setting_of(note)),
            );
        }
        Ok(fit)
    }

    /// The rectangle of each part of a `flow` frame inside `area`, in the order of the parts.
    pub(super) fn flow_areas(
        &mut self,
        frame: &FramePlace,
        area: Rect,
    ) -> Result<Vec<Rect>, ComposeRefusal> {
        let options = options(&frame.set)?;
        let fits = frame
            .children
            .iter()
            .map(|part| self.part_fit(part))
            .collect::<Result<Vec<Fit>, _>>()?;
        let items: Vec<FlowItem> = fits.iter().map(FlowItem::from).collect();
        let lines = flow::lines(to_float(area.width), &items, &options);
        let (heights, _scrolls) = flow::heights(to_float(area.height), &lines, &fits);
        let mut rects = Vec::with_capacity(items.len());
        let mut top = area.y;
        let mut left = area.height;
        for (line, wished) in lines.iter().zip(heights) {
            let height = to_pixels(wished).min(left);
            let mut x = line.offset;
            for width in &line.widths {
                rects.push(Rect {
                    x: area.x + i32::try_from(to_pixels(x)).unwrap_or(i32::MAX),
                    y: top,
                    width: to_pixels(*width),
                    height,
                });
                x += *width + options.gap;
            }
            left -= height;
            top = top.saturating_add(i32::try_from(height).unwrap_or(i32::MAX));
        }
        Ok(rects)
    }
}
