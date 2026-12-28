//! What the border admits: a module and how much the window needs from it.
//!
//! Pattern: Value object.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::module_name::ModuleName;

/// How much a window needs from a module: the lowest negotiated `FormSource` level at which the window can work. The border decides
/// with it whether the actor may connect; the display only carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Need {
    level: u32,
}

impl Need {
    /// A need of at least `level`.
    #[must_use]
    pub const fn at_least(level: u32) -> Self {
        Self { level }
    }

    /// The lowest level the window can work with.
    #[must_use]
    pub const fn level(self) -> u32 {
        self.level
    }
}

/// One module the border admits for a window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Admitted {
    /// The module.
    pub module: ModuleName,
    /// What the window needs from it.
    pub need: Need,
}
