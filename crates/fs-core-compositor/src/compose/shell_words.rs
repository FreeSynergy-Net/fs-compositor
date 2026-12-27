//! The words of the shell and the texts of the standard lines, read ONCE from the data files of the crate (`data/shell-words.toml`,
//! `data/shell-texts.toml`). Code keeps only the shape: a [`ShellWord`] cannot be made outside this reader, so a request that names a
//! word of the shell can only carry a word the table declares. The table is data: a new word or a new language is a new row.
//!
//! Pattern: Registry (data) read once at the edge into typed objects (parse, don't validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::OnceLock;

use crate::description::{CommandName, Name, Text};

const WORDS: &str = include_str!("../../data/shell-words.toml");
const TEXTS: &str = include_str!("../../data/shell-texts.toml");
const WORDS_FORMAT: &str = "fs-compositor-shell-words/1";
const TEXTS_FORMAT: &str = "fs-compositor-shell-texts/1";

/// The prefix of every word of the shell: a command word that starts with it is a word of the shell or it is refused at compose.
pub(crate) const SHELL_PREFIX: &str = "app.";

/// One word of the shell, declared by the table of the crate (it cannot be made anywhere else).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellWord {
    module: Name,
    word: CommandName,
    label: Name,
    shortcut: Text,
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

    /// The shortcut of its standard line, in the notation of the description format.
    #[must_use]
    pub fn shortcut(&self) -> &Text {
        &self.shortcut
    }

    /// Whether only a person's own press may do it (an AI actor may not); the sink reads this flag.
    #[must_use]
    pub fn human_only(&self) -> bool {
        self.human_only
    }
}

/// The table: the words of the shell, the label key of the program menu and the texts of the standard lines.
#[derive(Debug)]
pub(crate) struct ShellTable {
    program_label: Name,
    words: Vec<ShellWord>,
    texts: Vec<(Name, Name, String)>,
}

impl ShellTable {
    /// The table of this build, read once.
    ///
    /// # Panics
    /// Never for a build whose rows pass: the data files are part of the crate and a row reads them.
    pub(crate) fn builtin() -> &'static Self {
        static TABLE_ONCE: OnceLock<ShellTable> = OnceLock::new();
        TABLE_ONCE
            .get_or_init(|| Self::read(WORDS, TEXTS).expect("the shell tables of the crate read"))
    }

    /// Reads the two data files.
    pub(crate) fn read(words: &str, texts: &str) -> Result<Self, String> {
        let words: toml::Table = words.parse().map_err(|e: toml::de::Error| e.to_string())?;
        let texts: toml::Table = texts.parse().map_err(|e: toml::de::Error| e.to_string())?;
        check_format(&words, WORDS_FORMAT)?;
        check_format(&texts, TEXTS_FORMAT)?;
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
                        human_only: row
                            .get("human-only")
                            .and_then(toml::Value::as_bool)
                            .ok_or("a word has no human-only flag")?,
                    })
                })
                .collect::<Result<_, String>>()?,
            texts: rows(&texts, "message")?
                .iter()
                .map(|row| {
                    Ok((
                        name(text_of(row, "key")?)?,
                        name(text_of(row, "lang")?)?,
                        text_of(row, "text")?.to_owned(),
                    ))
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

    /// The text of a key in `language`, else the first language of the table that has the key.
    pub(crate) fn text(&self, key: &Name, language: &Name) -> Option<&str> {
        let mut rows = self.texts.iter().filter(|(k, _, _)| k == key);
        let first = rows.clone().next();
        rows.find(|(_, lang, _)| lang == language)
            .or(first)
            .map(|(_, _, text)| text.as_str())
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
    use crate::description::{CommandName, Name};

    fn name(text: &str) -> Name {
        Name::parse(text).expect("a name")
    }

    #[test]
    fn the_table_of_the_crate_reads_and_every_word_is_a_word_of_the_shell() {
        let table = ShellTable::builtin();
        assert!(!table.words().is_empty());
        for word in table.words() {
            assert!(word.word().as_str().starts_with(SHELL_PREFIX));
            assert_eq!(word.module().as_str(), "shell");
            assert!(
                word.human_only(),
                "the words of the shell are human only by default"
            );
            for key in [word.label()] {
                assert!(
                    table.text(key, &name("en")).is_some(),
                    "{} has a text",
                    key.as_str()
                );
            }
        }
        assert!(table.text(table.program_label(), &name("en")).is_some());
    }

    #[test]
    fn the_texts_are_looked_up_by_language_then_the_first_language_of_the_table() {
        let table = ShellTable::builtin();
        let quit = name("shell-quit");
        assert_eq!(table.text(&quit, &name("en")), Some("Quit"));
        assert_eq!(table.text(&quit, &name("de")), Some("Beenden"));
        assert_eq!(
            table.text(&quit, &name("fr")),
            Some("Quit"),
            "else the first language of the table"
        );
        assert_eq!(table.text(&name("shell-nothing"), &name("en")), None);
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
        let texts = super::TEXTS;
        assert!(ShellTable::read("format = \"other\"", texts).is_err());
        let words = super::WORDS.replace("human-only = true", "");
        assert!(ShellTable::read(&words, texts).is_err());
    }
}
