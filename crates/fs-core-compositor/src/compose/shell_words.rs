//! The words of the shell, read ONCE from the data file of the crate (`data/shell-words.toml`; the texts are not here: the host hands in
//! the shared pack, see `shared_texts`). Code keeps only the shape: a [`ShellWord`] cannot be made outside this reader, so a request that names a
//! word of the shell can only carry a word the table declares. The table is data: a new word or a new language is a new row.
//!
//! Pattern: Registry (data) read once at the edge into typed objects (parse, don't validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::OnceLock;

use fs_core_format_shortcut::Platform;

use crate::description::{CommandName, Name, Text};

const WORDS: &str = include_str!("../../data/shell-words.toml");
const WORDS_FORMAT: &str = "fs-compositor-shell-words/1";

/// The prefix of every word of the shell: a command word that starts with it is a word of the shell or it is refused at compose.
pub(crate) const SHELL_PREFIX: &str = "app.";

/// What the table says about the shortcut of a word on Apple.
#[derive(Clone, Debug, PartialEq, Eq)]
enum OnApple {
    /// The table names nothing: the shortcut is the same as on every other platform.
    SameShortcut,
    /// The table names an empty text: the word has NO shortcut on Apple (the operating system owns the key).
    NoShortcut,
    /// The table names a shortcut of its own for Apple.
    OwnShortcut(Text),
}

/// One word of the shell, declared by the table of the crate (it cannot be made anywhere else).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellWord {
    module: Name,
    word: CommandName,
    label: Name,
    shortcut: Text,
    on_apple: OnApple,
    human_only: bool,
}

impl ShellWord {
    /// The module that answers the word (`shell`).
    #[must_use]
    pub fn module(&self) -> &Name {
        &self.module
    }

    /// The command word, for example `app.quit`.
    #[must_use]
    pub fn word(&self) -> &CommandName {
        &self.word
    }

    /// The text key of the label of its standard line.
    #[must_use]
    pub fn label(&self) -> &Name {
        &self.label
    }

    /// The shortcut of its standard line on `platform`, in the notation of the description format; none when the line has no shortcut there.
    #[must_use]
    pub fn shortcut_for(&self, platform: Platform) -> Option<&Text> {
        match (&self.on_apple, platform) {
            (OnApple::NoShortcut, Platform::Apple) => None,
            (OnApple::OwnShortcut(own), Platform::Apple) => Some(own),
            _ => Some(&self.shortcut),
        }
    }

    /// Whether only a person's own press may do it (an AI actor may not); the sink reads this flag.
    #[must_use]
    pub fn human_only(&self) -> bool {
        self.human_only
    }
}

/// The table: the words of the shell and the label key of the program menu.
#[derive(Debug)]
pub(crate) struct ShellTable {
    program_label: Name,
    words: Vec<ShellWord>,
}

impl ShellTable {
    /// The table of this build, read once.
    ///
    /// # Panics
    /// Never for a build whose rows pass: the data files are part of the crate and a row reads them.
    pub(crate) fn builtin() -> &'static Self {
        static TABLE_ONCE: OnceLock<ShellTable> = OnceLock::new();
        TABLE_ONCE.get_or_init(|| Self::read(WORDS).expect("the shell tables of the crate read"))
    }

    /// Reads the data file.
    pub(crate) fn read(words: &str) -> Result<Self, String> {
        let words: toml::Table = words.parse().map_err(|e: toml::de::Error| e.to_string())?;
        check_format(&words, WORDS_FORMAT)?;
        Ok(Self {
            program_label: name(text_of(&words, "program-label")?)?,
            words: rows(&words, "word")?
                .iter()
                .map(|row| {
                    Ok(ShellWord {
                        module: name(text_of(row, "module")?)?,
                        word: CommandName::parse(text_of(row, "word")?)
                            .ok_or("a word is not a command word")?,
                        label: name(text_of(row, "label")?)?,
                        shortcut: Text::parse(text_of(row, "shortcut")?)
                            .ok_or("a shortcut is not a text")?,
                        on_apple: match row.get("shortcut-apple") {
                            None => OnApple::SameShortcut,
                            Some(value) => {
                                let text = value.as_str().ok_or("shortcut-apple is not a text")?;
                                if text.is_empty() {
                                    OnApple::NoShortcut
                                } else {
                                    OnApple::OwnShortcut(
                                        Text::parse(text).ok_or("shortcut-apple is not a text")?,
                                    )
                                }
                            }
                        },
                        human_only: row
                            .get("human-only")
                            .and_then(toml::Value::as_bool)
                            .ok_or("a word has no human-only flag")?,
                    })
                })
                .collect::<Result<_, String>>()?,
        })
    }

    /// The words, in the order of the table.
    pub(crate) fn words(&self) -> &[ShellWord] {
        &self.words
    }

    /// The declared word of this command word, if the table has it.
    pub(crate) fn word(&self, command: &CommandName) -> Option<&ShellWord> {
        self.words.iter().find(|w| &w.word == command)
    }

    /// The text key of the label of the program menu.
    pub(crate) fn program_label(&self) -> &Name {
        &self.program_label
    }
}

fn check_format(table: &toml::Table, wanted: &str) -> Result<(), String> {
    (text_of(table, "format")? == wanted)
        .then_some(())
        .ok_or_else(|| format!("the format is not {wanted}"))
}

fn text_of<'a>(table: &'a toml::Table, key: &str) -> Result<&'a str, String> {
    table
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("`{key}` is missing or not a text"))
}

fn name(text: &str) -> Result<Name, String> {
    Name::parse(text).ok_or_else(|| format!("`{text}` is not a name"))
}

fn rows<'a>(table: &'a toml::Table, key: &str) -> Result<Vec<&'a toml::Table>, String> {
    let list = table
        .get(key)
        .and_then(toml::Value::as_array)
        .ok_or_else(|| format!("`{key}` rows are missing"))?;
    list.iter()
        .map(|row| {
            row.as_table()
                .ok_or_else(|| format!("a `{key}` row is no table"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{SHELL_PREFIX, ShellTable};
    use crate::description::CommandName;
    use fs_core_format_shortcut::Platform;

    #[test]
    fn the_table_of_the_crate_reads_and_every_word_is_a_word_of_the_shell() {
        let table = ShellTable::builtin();
        assert_ne!(table.words().len(), 0);
        for word in table.words() {
            assert!(word.word().as_str().starts_with(SHELL_PREFIX));
            assert_eq!(word.module().as_str(), "shell");
            assert!(
                word.human_only(),
                "the words of the shell are human only by default"
            );
        }
    }

    #[test]
    fn quit_has_no_shortcut_on_apple_and_the_primary_shortcut_elsewhere() {
        let quit = ShellTable::builtin()
            .word(&CommandName::parse("app.quit").unwrap())
            .unwrap();
        assert!(quit.shortcut_for(Platform::Apple).is_none());
        for platform in [Platform::Linux, Platform::Windows] {
            assert_eq!(
                quit.shortcut_for(platform).map(|text| text.as_str()),
                Some("Primary+Q")
            );
        }
    }

    #[test]
    fn a_word_that_the_table_does_not_declare_is_none() {
        let table = ShellTable::builtin();
        assert!(
            table
                .word(&CommandName::parse("app.quit").unwrap())
                .is_some()
        );
        assert!(
            table
                .word(&CommandName::parse("app.other").unwrap())
                .is_none()
        );
    }

    #[test]
    fn a_table_with_a_wrong_format_or_a_missing_flag_is_refused() {
        assert!(ShellTable::read("format = \"other\"").is_err());
        let words = super::WORDS.replace("human-only = true", "");
        assert!(ShellTable::read(&words).is_err());
    }
}
