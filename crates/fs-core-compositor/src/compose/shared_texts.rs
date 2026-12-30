//! The shared texts the host hands in: the one shared pack of the shell texts (key, language, text) as a typed value, built by the host
//! from the pack itself and passed through the compose settings. The compositor keeps no text of its own: a key the description's own
//! messages lack is looked up here, and a key that is not here too has no text (the label stays empty).
//!
//! Pattern: Value object (a plain table, no reading, no file, no language of its own).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::description::Name;

/// The shared texts: key, language, text. A plain constructor and a lookup; the host builds it from the shared pack.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedTexts {
    rows: Vec<(Name, Name, String)>,
}

impl SharedTexts {
    /// No texts.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With one more text of `key` in `language`.
    #[must_use]
    pub fn with(mut self, key: Name, language: Name, text: &str) -> Self {
        self.rows.push((key, language, text.to_owned()));
        self
    }

    /// The text of `key` in `language`, else the first language the pack has for the key; none when the pack has no row for the key.
    #[must_use]
    pub fn lookup(&self, key: &Name, language: &Name) -> Option<&str> {
        let mut found = self.rows.iter().filter(|(k, _, _)| k == key);
        let first = found.clone().next();
        found
            .find(|(_, lang, _)| lang == language)
            .or(first)
            .map(|(_, _, text)| text.as_str())
    }
}

impl super::settings::ComposeSettings {
    /// With the shared texts the host hands in (the shared pack of the shell texts): the label of a standard line is looked up there when
    /// the messages of the description lack its key. Default: none, so the label of such a line stays empty.
    #[must_use]
    pub fn with_shared_texts(mut self, texts: SharedTexts) -> Self {
        self.shared_texts = texts;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::SharedTexts;
    use crate::description::Name;

    fn name(text: &str) -> Name {
        Name::parse(text).expect("a name")
    }

    #[test]
    fn a_text_is_found_by_language_then_by_the_first_language_of_the_key() {
        let pack = SharedTexts::new()
            .with(name("a-key"), name("aa"), "first")
            .with(name("a-key"), name("bb"), "second");
        assert_eq!(pack.lookup(&name("a-key"), &name("bb")), Some("second"));
        assert_eq!(pack.lookup(&name("a-key"), &name("cc")), Some("first"));
        assert_eq!(pack.lookup(&name("other"), &name("aa")), None);
        assert_eq!(SharedTexts::new().lookup(&name("a-key"), &name("aa")), None);
    }
}
