//! The closed words of a description: the page frame, the navigation, the menu kinds, the action triggers and the other enums. A word
//! that is not here is refused by the reader; the words nobody uses are NOT ported (see `CHECKLIST.md`).
//!
//! Pattern: Value object (a closed enum with a one-to-one text form, declared once by a macro).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// A closed set of words with a text form.
pub trait Word: Sized + Copy + 'static {
    /// Every word, in declaration order.
    const ALL: &'static [Self];

    /// The text form of the word.
    fn word(self) -> &'static str;

    /// The word of a text, or `None`.
    #[must_use]
    fn from_word(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|w| w.word() == text)
    }
}

macro_rules! closed_words {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[non_exhaustive]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name { $($(#[$vdoc])* $variant),+ }

        impl Word for $name {
            const ALL: &'static [Self] = &[$(Self::$variant),+];

            fn word(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
        }
    };
}

closed_words! {
    /// The frame of a page (the shape of its window).
    PageFrame {
        /// The workbench frame (82 of the 88 pages of the real descriptions).
        Workbench => "workbench",
        /// The frame of a whole application window.
        AppWindow => "app-window",
        /// The frame of a detail page.
        DetailPage => "detail-page",
    }
}

closed_words! {
    /// The frame of a place that holds places of its own.
    PlaceFrame {
        /// Children side by side along an axis.
        Split => "split",
        /// Children as tabs.
        Tabs => "tabs",
        /// Parts in reading order in lines; they shrink to their smallest width before they wrap.
        Flow => "flow",
    }
}

closed_words! {
    /// How a page moves between its places.
    Navigation {
        /// One place at a time.
        Single => "single",
        /// A list and its detail.
        ListDetail => "list-detail",
    }
}

closed_words! {
    /// The kind of a menu line.
    MenuKind {
        /// A menu with entries.
        Menu => "menu",
        /// The standard program menu.
        StandardProgram => "standard-program",
        /// The standard help menu.
        StandardHelp => "standard-help",
        /// A line that runs a command of a source.
        Command => "command",
        /// A line that opens a view.
        View => "view",
        /// A separator line.
        Separator => "separator",
    }
}

closed_words! {
    /// When a menu line applies (the line is always shown when the word is absent).
    MenuCondition {
        /// Only while something is selected.
        Selected => "selected",
    }
}

closed_words! {
    /// What triggers an action: the ten triggers real descriptions use (of 21 defined; see [`DROPPED_TRIGGER_WORDS`]).
    Trigger {
        /// A button of the page.
        Button => "button",
        /// The activation of a place.
        Activate => "activate",
        /// A menu line.
        Menu => "menu",
        /// A drop onto a place.
        Drop => "drop",
        /// The quick-add field.
        QuickAdd => "quick-add",
        /// Moving an item.
        MoveItem => "move",
        /// Resizing an item.
        Resize => "resize",
        /// Connecting two items.
        Connect => "connect",
        /// Editing a connector.
        ConnectorEdit => "connector-edit",
        /// Creating an item by drawing.
        Create => "create",
    }
}

/// The 11 trigger words the old layout crate defined and no real description uses. They are not ported; the reader refuses them with
/// `trigger-not-ported`, every other unknown word (such as `save`) with `trigger-unknown`.
pub const DROPPED_TRIGGER_WORDS: [&str; 11] = [
    "key",
    "cell-edited",
    "row-add-requested",
    "card-placed",
    "select",
    "move-many",
    "order",
    "note",
    "view",
    "submit",
    "open",
];

closed_words! {
    /// How a view order names its key.
    OrderBy {
        /// By a field of the record.
        Field => "field",
        /// By a named order of the source.
        Order => "order",
    }
}

closed_words! {
    /// How a bound field is shown.
    BindRole {
        /// Short, in a row or a card.
        Compact => "compact",
        /// Shown, read only.
        Display => "display",
        /// An input.
        Input => "input",
    }
}

closed_words! {
    /// The confirmation an action asks first (the word absent: none).
    Confirmation {
        /// Ask the reader first.
        Confirm => "confirm",
    }
}
