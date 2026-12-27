//! The standard lines of the program menu: `standard-program` of a description stands for the lines of the shell. The lines are DATA (the
//! words of the shell with their label key and shortcut in `data/shell-words.toml`, the texts in `data/shell-texts.toml`, both read once
//! by [`super::shell_words`]); this file keeps only the expansion of the menu tree. A new standard line is a new row of the data.
//! `standard-help` stays out until it has a line.
//!
//! The texts: the keys are looked up in the messages of the description like any key; a key it lacks is looked up in the shell texts of
//! the crate (the same keys and words as the shared shell texts), so a bare description still shows a working menu.
//!
//! Pattern: Registry (data) plus a pure expansion of the menu tree.
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::shell_words::{ShellTable, ShellWord};
use crate::description::{ElementId, MenuKind, MenuLine};

/// The word of the shell a menu line stands for: only a line that came from the expansion of a standard line (marked there), never a
/// line a description writes itself, whatever command word it names.
pub(crate) fn shell_of(line: &MenuLine) -> Option<ShellWord> {
    if !line.standard {
        return None;
    }
    let (_, command) = line.command.as_ref()?;
    ShellTable::builtin().word(command).cloned()
}

fn program_menu() -> MenuLine {
    let table = ShellTable::builtin();
    MenuLine {
        element: ElementId::parse("menu:standard-program").expect("a valid id"),
        kind: MenuKind::Menu,
        label: Some(table.program_label().clone()),
        command: None,
        on: None,
        confirm: false,
        shortcut: None,
        view: None,
        standard: true,
        children: table
            .words()
            .iter()
            .map(|line| MenuLine {
                element: ElementId::parse(&format!(
                    "menu:standard-program.{}",
                    line.word().as_str()
                ))
                .expect("a valid id"),
                kind: MenuKind::Command,
                label: Some(line.label().clone()),
                command: Some((0, line.word().clone())),
                on: None,
                confirm: false,
                shortcut: Some(line.shortcut().clone()),
                view: None,
                standard: true,
                children: Vec::new(),
            })
            .collect(),
    }
}

/// The menu of a description with its standard lines expanded: `standard-program` becomes the program menu of the registry,
/// `standard-help` is left out (no line yet).
pub(crate) fn expanded(lines: &[MenuLine]) -> Vec<MenuLine> {
    lines
        .iter()
        .filter_map(|line| match line.kind {
            MenuKind::StandardProgram => Some(program_menu()),
            MenuKind::StandardHelp => None,
            _ => Some(MenuLine {
                children: expanded(&line.children),
                ..line.clone()
            }),
        })
        .collect()
}
