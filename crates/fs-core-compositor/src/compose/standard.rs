//! The standard lines of the program menu, as DATA: `standard-program` of a description stands for the lines of the shell. One entry of the
//! registry is one line (its text key, its shortcut, what it does); a new standard line is a new entry, no match over ids. Today the
//! registry holds `app.quit` only: the compositor closes the window itself. The other standard words (settings, help, about, undo, redo,
//! open-row) need an answer of the shell and wait for the `Shell` port (CHECKLIST); `standard-help` stays out until it has a line.
//!
//! The texts: the keys are looked up in the messages of the description like any key; a key it lacks falls back to the English text of
//! the registry, so a bare description still shows a working menu.
//!
//! Pattern: Registry (data) plus a pure expansion of the menu tree.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::description::{CommandName, ElementId, MenuKind, MenuLine, Name, Text};

/// What a standard line does that is not a command of a source: the compositor does it itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shell {
    /// Closes the window.
    Quit,
}

/// One standard line.
struct Standard {
    /// The command word (no source behind it).
    word: &'static str,
    /// What the compositor does.
    shell: Shell,
    /// The text key of the label.
    label: &'static str,
    /// The English text when the description has none.
    english: &'static str,
    /// The shortcut, in the notation of the description format.
    shortcut: &'static str,
}

const PROGRAM_MENU_LABEL: (&str, &str) = ("shell-menu-program", "Program");

const PROGRAM: [Standard; 1] = [Standard {
    word: "app.quit",
    shell: Shell::Quit,
    label: "shell-quit",
    english: "Quit",
    shortcut: "Primary+Q",
}];

/// The English text of a standard key, when the description has no message for it.
pub(crate) fn english(key: &str) -> Option<&'static str> {
    if key == PROGRAM_MENU_LABEL.0 {
        return Some(PROGRAM_MENU_LABEL.1);
    }
    PROGRAM.iter().find(|s| s.label == key).map(|s| s.english)
}

/// What a menu line does for the compositor itself: only a line that came from the expansion of a standard line (marked there), never a
/// line a description writes itself, whatever command word it names.
pub(crate) fn shell_of(line: &MenuLine) -> Option<Shell> {
    if !line.standard {
        return None;
    }
    let (_, command) = line.command.as_ref()?;
    PROGRAM
        .iter()
        .find(|s| s.word == command.as_str())
        .map(|s| s.shell)
}

fn program_menu() -> MenuLine {
    MenuLine {
        element: ElementId::parse("menu:standard-program").expect("a valid id"),
        kind: MenuKind::Menu,
        label: Name::parse(PROGRAM_MENU_LABEL.0),
        command: None,
        on: None,
        confirm: false,
        shortcut: None,
        view: None,
        standard: true,
        children: PROGRAM
            .iter()
            .map(|line| MenuLine {
                element: ElementId::parse(&format!("menu:standard-program.{}", line.word))
                    .expect("a valid id"),
                kind: MenuKind::Command,
                label: Name::parse(line.label),
                command: CommandName::parse(line.word).map(|word| (0, word)),
                on: None,
                confirm: false,
                shortcut: Text::parse(line.shortcut),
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
