//! The chart as a whole: rows, bars and links, and the check of the values the drawer relies on.
//!
//! Pattern: Value Object with one pure check (no state, no handler).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{BTreeMap, BTreeSet};

use crate::gantt::{FULL, GanttBar, GanttLink, GanttProblem, GanttRow, GanttState};

/// What the chart shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gantt {
    /// The rows, top first.
    pub rows: Vec<GanttRow>,
    /// The bars.
    pub bars: Vec<GanttBar>,
    /// The dependency arrows.
    pub links: Vec<GanttLink>,
}

impl Gantt {
    /// The state that replaces the chart, if there is one: no bar is `Empty`.
    pub fn state(&self) -> Option<GanttState> {
        self.bars.is_empty().then_some(GanttState::Empty)
    }

    /// Everything wrong with the values, in the order rows, bars, links; empty when the chart can be drawn as it is.
    pub fn problems(&self) -> Vec<GanttProblem> {
        let mut out = Vec::new();
        let mut rows = BTreeSet::new();
        for row in &self.rows {
            if !rows.insert(row.id.as_str()) {
                out.push(GanttProblem::DuplicateId(row.id.clone()));
            }
        }
        let mut bars = BTreeSet::new();
        for bar in &self.bars {
            if !bars.insert(bar.id.as_str()) {
                out.push(GanttProblem::DuplicateId(bar.id.clone()));
            }
            if bar.end < bar.start {
                out.push(GanttProblem::EndBeforeStart(bar.id.clone()));
            }
            if bar.progress.is_some_and(|p| p > FULL) {
                out.push(GanttProblem::ProgressAbove100(bar.id.clone()));
            }
            if !rows.contains(bar.row.as_str()) {
                out.push(GanttProblem::UnknownRow(bar.id.clone()));
            }
        }
        for link in &self.links {
            for end in [&link.from, &link.to] {
                if !bars.contains(end.as_str()) {
                    out.push(GanttProblem::UnknownBar(end.clone()));
                }
            }
        }
        out.extend(self.cycles());
        out
    }

    /// The self links and the bars where a cycle of links closes, each reported once, in the order of the bars.
    fn cycles(&self) -> Vec<GanttProblem> {
        let mut next: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut out = Vec::new();
        for link in &self.links {
            if link.from == link.to {
                out.push(GanttProblem::SelfLink(link.from.clone()));
            } else {
                next.entry(link.from.as_str())
                    .or_default()
                    .push(link.to.as_str());
            }
        }
        let mut done = BTreeSet::new();
        let mut closing = BTreeSet::new();
        for bar in &self.bars {
            let mut path = Vec::new();
            walk(bar.id.as_str(), &next, &mut path, &mut done, &mut closing);
        }
        for bar in &self.bars {
            if closing.contains(bar.id.as_str()) {
                out.push(GanttProblem::LinkCycle(bar.id.clone()));
            }
        }
        out
    }
}

/// Depth first from `at`; a bar met again on the path closes a cycle.
fn walk<'a>(
    at: &'a str,
    next: &BTreeMap<&'a str, Vec<&'a str>>,
    path: &mut Vec<&'a str>,
    done: &mut BTreeSet<&'a str>,
    closing: &mut BTreeSet<&'a str>,
) {
    if path.contains(&at) {
        closing.insert(at);
        return;
    }
    if !done.insert(at) {
        return;
    }
    path.push(at);
    for to in next.get(at).into_iter().flatten() {
        walk(*to, next, path, done, closing);
    }
    path.pop();
}
