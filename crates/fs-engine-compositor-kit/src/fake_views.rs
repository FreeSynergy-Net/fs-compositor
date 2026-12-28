//! The fake of the live views of the window table: a view shows the text a test last set for its name.
//!
//! Pattern: Fake (a scripted answer behind a port). Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_engine_compositor::description::Name;
use fs_engine_compositor::windows::Views;
use fs_engine_compositor_sources::Caller;

/// Live views a test sets and changes: a view shows the text last set for its name, and nothing before. Clones share the texts.
#[derive(Clone, Debug, Default)]
pub struct FakeViews {
    shown: Arc<Mutex<HashMap<String, String>>>,
    hidden_from_ai: Arc<Mutex<std::collections::HashSet<String>>>,
    language: Arc<Mutex<Option<String>>>,
}

impl FakeViews {
    /// No view shows anything.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The view `name` shows `text` from now on.
    ///
    /// # Panics
    /// When the lock of another test thread was poisoned.
    pub fn show(&self, name: &str, text: &str) {
        self.shown
            .lock()
            .expect("fake views lock")
            .insert(name.to_owned(), text.to_owned());
    }
}

impl FakeViews {
    /// The texts of the descriptions are looked up in `language` from now on (`None`: the language of the compose settings again).
    ///
    /// # Panics
    /// When the lock of another test thread was poisoned.
    pub fn set_language(&self, language: Option<&str>) {
        *self.language.lock().expect("fake views lock") = language.map(str::to_owned);
    }
}

impl FakeViews {
    /// The view `name` shows nothing to an AI actor (a ceiling of the AI seat), while a starter still reads it.
    ///
    /// # Panics
    /// When the lock of another test thread was poisoned.
    pub fn hide_from_ai(&self, name: &str) {
        self.hidden_from_ai
            .lock()
            .expect("fake views lock")
            .insert(name.to_owned());
    }
}

impl Views for FakeViews {
    fn language(&self, _caller: &Caller) -> Option<Name> {
        self.language
            .lock()
            .expect("fake views lock")
            .as_deref()
            .and_then(Name::parse)
    }

    fn text(&self, caller: &Caller, view: &Name) -> Option<String> {
        let ai = caller.actor.0.starts_with("ai:");
        if ai
            && self
                .hidden_from_ai
                .lock()
                .expect("fake views lock")
                .contains(view.as_str())
        {
            return None;
        }
        self.shown
            .lock()
            .expect("fake views lock")
            .get(view.as_str())
            .cloned()
    }
}
