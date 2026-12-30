//! The key of the layout of one grid: the place of the grid, one text, defined ONCE for every side (the compositor that applies the layout and
//! the settings module that stores it).
//!
//! Pattern: Value Object with a checked constructor (the key is `program/frontend/grid`, each part a kebab word; the program word comes from the
//! kind the frontend extends by ONE rule).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The most characters of one part of the key.
pub const PART_MOST: usize = 64;

/// Why a key is refused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyProblem {
    /// A part is no kebab word: 1 to [`PART_MOST`] characters of `a-z`, `0-9` and `-`, no hyphen at an end or twice.
    BadPart,
    /// The text is not three parts divided by `/`.
    BadShape,
}

/// The key of the layout of one grid.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridKey(String);

fn kebab(part: &str) -> bool {
    (1..=PART_MOST).contains(&part.len())
        && !part.starts_with('-')
        && !part.ends_with('-')
        && !part.contains("--")
        && part
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl GridKey {
    /// The key of the grid `grid` of the frontend `frontend` of the program `program`.
    ///
    /// # Errors
    /// [`KeyProblem::BadPart`] when a part is no kebab word.
    pub fn new(program: &str, frontend: &str, grid: &str) -> Result<Self, KeyProblem> {
        if ![program, frontend, grid].into_iter().all(kebab) {
            return Err(KeyProblem::BadPart);
        }
        Ok(Self(format!("{program}/{frontend}/{grid}")))
    }

    /// Reads a key from its text (the text a record holds).
    ///
    /// # Errors
    /// [`KeyProblem`].
    pub fn parse(text: &str) -> Result<Self, KeyProblem> {
        let mut parts = text.split('/');
        match (parts.next(), parts.next(), parts.next(), parts.next()) {
            (Some(program), Some(frontend), Some(grid), None) => Self::new(program, frontend, grid),
            _ => Err(KeyProblem::BadShape),
        }
    }

    /// The text of the key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The program word of the kind a frontend extends (`net.freesynergy.Tasks` gives `tasks`, `net.freesynergy.ScreenShots` gives `screen-shots`):
/// the last word of the kind, an upper-case letter after a lower-case letter or a digit starts a new hyphenated word, everything in lower case.
/// `None` when the result is no kebab word.
#[must_use]
pub fn program_word(kind: &str) -> Option<String> {
    let last = kind.rsplit('.').next()?;
    let mut word = String::with_capacity(last.len() + 4);
    let mut before: Option<char> = None;
    for character in last.chars() {
        if character.is_ascii_uppercase()
            && before.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            word.push('-');
        }
        word.push(character.to_ascii_lowercase());
        before = Some(character);
    }
    kebab(&word).then_some(word)
}
