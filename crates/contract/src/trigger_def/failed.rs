//! Is a refusal of a trigger kind.

use crate::trigger_def::Trouble;

/// A refusal of a trigger kind: the trouble, the line of the text it is on and the field it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub(super) trouble: Trouble,
    pub(super) line: usize,
    pub(super) field: String,
}

impl Failed {
    /// The trouble.
    #[must_use]
    pub fn trouble(&self) -> Trouble {
        self.trouble.clone()
    }

    /// The line of the text.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// The field it names, as a path of the file: `kinds.Late.calls.operation`.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The trouble's code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.trouble.code()
    }
}
