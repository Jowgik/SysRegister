//! Is a refusal of the definitions.

use crate::definitions::Fault;
use engine::words::Said;

/// A refusal of the definitions: the fault, the line of the text it is on (1 when the text has no line for it) and the field it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub(super) fault: Fault,
    pub(super) line: usize,
    pub(super) field: String,
}

impl Refused {
    /// The fault `fault` on `line`, naming `field`.
    #[must_use]
    pub fn new(fault: Fault, line: usize, field: &str) -> Self {
        Self { fault, line, field: String::from(field) }
    }

    /// The fault.
    #[must_use]
    pub fn fault(&self) -> Fault {
        self.fault.clone()
    }

    /// The line of the text.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// The field it names, as a path of the file: `kinds.Note.facts.price`.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The fault's code: a refusal of the definitions shows its fault's.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.fault.code()
    }

    /// The fault's class: a refusal of the definitions is answered under its fault's.
    #[must_use]
    pub const fn class(&self) -> base::RefusalClass {
        self.fault.class()
    }

    /// The fault's words: a refusal of the definitions says what its fault says.
    #[must_use]
    pub const fn words(&self) -> Said {
        self.fault.words()
    }

    /// The fault's number.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.fault.number()
    }
}

impl base::Passed for Refused {
    fn passage(&self) -> Vec<i64> {
        base::Passed::passage(&self.fault)
    }

    fn from_passage(_passage: &[i64], _number: i64) -> Result<Self, base::refusal::Refusal> {
        Err(base::refusal::Refusal::CodeUnknown)
    }
}
