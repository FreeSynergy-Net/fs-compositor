//! The standard lines of the program menu: `standard-program` of a description stands for the lines of the shell. The lines are DATA (the
//! words of the shell with their label key and shortcut in `data/shell-words.toml`, read once by [`super::shell_words`]); this file keeps
//! only the expansion of the menu tree. A new standard line is a new row of the data. `standard-help` stays out until it has a line.
//!
//! The texts: the label of a standard line comes from the shared texts the host hands in through the compose settings
//! ([`super::SharedTexts`]) only, else it is the key itself; a description cannot word these lines. The compositor holds no text.
//!
//! Pattern: Registry (data) plus a pure expansion of the menu tree.
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::shell_words::{SHELL_PREFIX, ShellTable, ShellWord};
use fs_core_format_shortcut::Platform;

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

/// A line of a description that names a word of the shell (`app.*`) the table does not declare is refused: the shell answers only the words
/// of its table. (A declared word on a line of the description's own is a command like any other: only the expansion makes a shell word.)
///
/// # Errors
/// `shell-word-unknown`.
pub(crate) fn check_word(line: &MenuLine) -> Result<(), ComposeRefusal> {
    match &line.command {
        Some((_, command))
            if !line.standard
                && command.as_str().starts_with(SHELL_PREFIX)
                && ShellTable::builtin().word(command).is_none() =>
        {
            Err(refuse(
                ComposeCode::ShellWordUnknown,
                "word",
                command.as_str(),
            ))
        }
        _ => Ok(()),
    }
}

fn program_menu(platform: Platform) -> MenuLine {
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
                shortcut: line.shortcut_for(platform).cloned(),
                view: None,
                standard: true,
                children: Vec::new(),
            })
            .collect(),
    }
}

/// The menu of a description with its standard lines expanded for `platform` (a standard line may have no shortcut on a platform):
/// `standard-program` becomes the program menu of the registry,
/// `standard-help` is left out (no line yet).
pub(crate) fn expanded(lines: &[MenuLine], platform: Platform) -> Vec<MenuLine> {
    lines
        .iter()
        .filter_map(|line| match line.kind {
            MenuKind::StandardProgram => Some(program_menu(platform)),
            MenuKind::StandardHelp => None,
            _ => Some(MenuLine {
                children: expanded(&line.children, platform),
                ..line.clone()
            }),
        })
        .collect()
}
