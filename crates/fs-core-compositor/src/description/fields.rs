//! Closed-schema access to one TOML table: every key must be asked for, a key nobody asked for is refused at `finish` (a description is
//! a contract, nothing is ignored). The first problem ends the reading.
//!
//! Pattern: Cursor over a table (take what you read, refuse what is left).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};
use super::words::Word;

/// One table with the keys not yet read, and the path of the table in the file.
pub(crate) struct Fields {
    table: toml::Table,
    at: String,
}

type Found<T> = Result<T, DescriptionRefusal>;

impl Fields {
    pub(crate) fn root(table: toml::Table) -> Self {
        Self {
            table,
            at: String::new(),
        }
    }

    pub(crate) fn at(&self) -> &str {
        &self.at
    }

    pub(crate) fn fail(&self, code: DescriptionCode, key: &str) -> DescriptionRefusal {
        refuse_at(code, &self.at).with_text("key", key)
    }

    fn child_path(&self, key: &str) -> String {
        if self.at.is_empty() {
            key.to_owned()
        } else {
            format!("{}.{key}", self.at)
        }
    }

    pub(crate) fn text(&mut self, key: &str) -> Found<Option<String>> {
        match self.table.remove(key) {
            None => Ok(None),
            Some(toml::Value::String(text)) => Ok(Some(text)),
            Some(_) => Err(self.fail(DescriptionCode::TypeWrong, key)),
        }
    }

    pub(crate) fn req_text(&mut self, key: &str) -> Found<String> {
        self.text(key)?
            .ok_or_else(|| self.fail(DescriptionCode::KeyMissing, key))
    }

    /// A text parsed into a typed name; `what` names the grammar in the refusal.
    pub(crate) fn typed<T>(
        &mut self,
        key: &str,
        what: &str,
        parse: fn(&str) -> Option<T>,
    ) -> Found<Option<T>> {
        let Some(text) = self.text(key)? else {
            return Ok(None);
        };
        parse(&text).map(Some).ok_or_else(|| {
            self.fail(DescriptionCode::NameBad, key)
                .with_text("what", what)
        })
    }

    pub(crate) fn req_typed<T>(
        &mut self,
        key: &str,
        what: &str,
        parse: fn(&str) -> Option<T>,
    ) -> Found<T> {
        self.typed(key, what, parse)?
            .ok_or_else(|| self.fail(DescriptionCode::KeyMissing, key))
    }

    pub(crate) fn word<W: Word>(&mut self, key: &str) -> Found<Option<W>> {
        let Some(text) = self.text(key)? else {
            return Ok(None);
        };
        W::from_word(&text).map(Some).ok_or_else(|| {
            self.fail(DescriptionCode::WordUnknown, key)
                .with_text("word", text)
        })
    }

    pub(crate) fn req_word<W: Word>(&mut self, key: &str) -> Found<W> {
        self.word(key)?
            .ok_or_else(|| self.fail(DescriptionCode::KeyMissing, key))
    }

    pub(crate) fn uint(&mut self, key: &str) -> Found<Option<u32>> {
        match self.table.remove(key) {
            None => Ok(None),
            Some(toml::Value::Integer(number)) => u32::try_from(number)
                .map(Some)
                .map_err(|_| self.fail(DescriptionCode::TypeWrong, key)),
            Some(_) => Err(self.fail(DescriptionCode::TypeWrong, key)),
        }
    }

    pub(crate) fn req_uint(&mut self, key: &str) -> Found<u32> {
        self.uint(key)?
            .ok_or_else(|| self.fail(DescriptionCode::KeyMissing, key))
    }

    pub(crate) fn flag(&mut self, key: &str) -> Found<Option<bool>> {
        match self.table.remove(key) {
            None => Ok(None),
            Some(toml::Value::Boolean(flag)) => Ok(Some(flag)),
            Some(_) => Err(self.fail(DescriptionCode::TypeWrong, key)),
        }
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.table.contains_key(key)
    }

    /// A table value as it stands (its keys are not read here).
    pub(crate) fn raw_table(&mut self, key: &str) -> Found<Option<toml::Table>> {
        match self.table.remove(key) {
            None => Ok(None),
            Some(toml::Value::Table(table)) => Ok(Some(table)),
            Some(_) => Err(self.fail(DescriptionCode::TypeWrong, key)),
        }
    }

    /// A list of tables (`[[key]]`), at most `ceiling` rows; `what` names the list in `too-many`.
    pub(crate) fn rows(&mut self, key: &str, what: &str, ceiling: u32) -> Found<Vec<Fields>> {
        let Some(value) = self.table.remove(key) else {
            return Ok(Vec::new());
        };
        let toml::Value::Array(items) = value else {
            return Err(self.fail(DescriptionCode::TypeWrong, key));
        };
        if items.len() as u64 > u64::from(ceiling) {
            return Err(self
                .fail(DescriptionCode::TooMany, key)
                .with_text("what", what)
                .with_number("count", items.len() as u64)
                .with_number("ceiling", ceiling.into()));
        }
        let path = self.child_path(key);
        items
            .into_iter()
            .enumerate()
            .map(|(index, item)| match item {
                toml::Value::Table(table) => Ok(Self {
                    table,
                    at: format!("{path}[{index}]"),
                }),
                _ => Err(self.fail(DescriptionCode::TypeWrong, key)),
            })
            .collect()
    }

    /// Refuses the first key nobody read.
    pub(crate) fn finish(self) -> Found<()> {
        match self.table.into_iter().next() {
            Some((key, _)) => {
                Err(refuse_at(DescriptionCode::KeyUnknown, &self.at).with_text("key", key))
            }
            None => Ok(()),
        }
    }
}
