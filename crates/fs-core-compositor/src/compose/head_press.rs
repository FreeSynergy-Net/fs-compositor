//! What a press on the open head menu finds: the line under the pointer.
//!
//! Pattern: Pure query over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::Point;

use super::head_menu::HeadAction;
use super::routes::Composed;

impl Composed {
    /// The line of the open head menu under the point, if any: what a press does, and whether the menu stays open after it (the entry says so).
    #[must_use]
    pub fn head_line_at(&self, point: Point) -> Option<(HeadAction, bool)> {
        self.head_lines.iter().find_map(|line| {
            let (x, y, width, height) = line.rect;
            let inside = point.x >= x
                && point.y >= y
                && i64::from(point.x) < i64::from(x) + i64::from(width)
                && i64::from(point.y) < i64::from(y) + i64::from(height);
            inside.then(|| (line.action.clone(), line.stays_open))
        })
    }

    /// Whether a head menu is drawn.
    #[must_use]
    pub fn head_menu_open(&self) -> bool {
        !self.head_lines.is_empty()
    }
}
