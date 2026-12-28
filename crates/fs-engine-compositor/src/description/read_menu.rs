//! The menu tree: lines with `entries` below them, read recursively up to the nesting limit.
//!
//! Pattern: Composite reader (recursion like the places).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};
use super::fields::Fields;
use super::model::MenuLine;
use super::names::{CommandName, Name, Text};
use super::read::{Reader, element};
use super::words::{Confirmation, MenuCondition, MenuKind};

type Found<T> = Result<T, DescriptionRefusal>;

impl Reader<'_> {
    pub(crate) fn menu(&mut self, parent: &mut Fields) -> Found<Vec<MenuLine>> {
        self.menu_rows(parent, "menu", 1)
    }

    fn menu_rows(&mut self, parent: &mut Fields, key: &str, depth: u32) -> Found<Vec<MenuLine>> {
        if depth > self.limits.nesting {
            return Err(refuse_at(DescriptionCode::NestingTooDeep, parent.at())
                .with_number("ceiling", self.limits.nesting.into()));
        }
        let mut lines = Vec::new();
        for mut row in parent.rows(key, "menu-lines", self.limits.menu_lines)? {
            self.menu_lines += 1;
            if self.menu_lines > self.limits.menu_lines {
                return Err(row
                    .fail(DescriptionCode::TooMany, key)
                    .with_text("what", "menu-lines")
                    .with_number("count", self.menu_lines.into())
                    .with_number("ceiling", self.limits.menu_lines.into()));
            }
            lines.push(self.menu_line(&mut row, depth)?);
            row.finish()?;
        }
        Ok(lines)
    }

    fn menu_line(&mut self, row: &mut Fields, depth: u32) -> Found<MenuLine> {
        let element = element(row)?;
        let kind = row.word::<MenuKind>("kind")?.unwrap_or(MenuKind::Menu);
        let source = row.uint("source")?;
        let command = row.typed("command", "command", CommandName::parse)?;
        if source.is_some() != command.is_some() {
            return Err(row.fail(
                DescriptionCode::KeyMissing,
                if source.is_some() {
                    "command"
                } else {
                    "source"
                },
            ));
        }
        Ok(MenuLine {
            element,
            kind,
            label: row.typed("label", "name", Name::parse)?,
            command: source.zip(command),
            on: row.word::<MenuCondition>("on")?,
            confirm: row.word::<Confirmation>("confirm")?.is_some(),
            shortcut: row.typed("key", "text", Text::parse)?,
            view: row.typed("view", "name", Name::parse)?,
            children: self.menu_rows(row, "entries", depth + 1)?,
            standard: false,
        })
    }
}
