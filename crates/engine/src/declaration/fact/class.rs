//! A class of characters a text format admits.

use crate::declaration::refusal::FactRefusal as Refusal;
use crate::declaration::unicode::Unicode;

/// A class of characters a text format admits.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// The digits 0 to 9.
    Digit,
    /// A letter of any script: the property Alphabetic of Unicode 15.1 (`crate::declaration::letter`).
    Letter,
    /// The space character.
    Space,
    /// An ASCII punctuation mark, such as `+`, `-`, `.` or `@`.
    Punctuation,
    /// The line break `\n`, so a text may hold lines (a note, an address).
    LineBreak,
    /// The tab `\t`.
    Tab,
    /// A symbol: currency, mathematical, modifier or other symbol, emoji among them (general categories Sc, Sm, Sk and So of
    /// Unicode 15.1, `crate::declaration::symbol`).
    Symbol,
    /// A combining mark anywhere in the text, not only after a letter (general categories Mn, Mc and Me of Unicode 15.1,
    /// `crate::declaration::mark`).
    Mark,
    /// A punctuation mark of any script (general categories Pc, Pd, Ps, Pe, Pi, Pf and Po of Unicode 15.1,
    /// `crate::declaration::punctuation`). A class of its own, so the ASCII `Punctuation` bit keeps the meaning it was sealed with.
    UnicodePunctuation,
}

// Each class's bit, given once: a format's bits are read back by `from_number`, one match over this table (`Format::parse`). A
// stored bit means what it meant when it was sealed: a new class takes the next bit and no bit is ever renumbered.
base::numbered!(
    Class,
    bit,
    Refusal::LimitOutOfType,
    Digit = 1,
    Letter = 2,
    Space = 4,
    Punctuation = 8,
    LineBreak = 16,
    Tab = 32,
    Symbol = 64,
    Mark = 128,
    UnicodePunctuation = 256
);

impl Class {
    /// The Unicode version of the table this class reads, or none for a class of ASCII or of named characters, which no Unicode
    /// version moves. The class's bit names the table, so the version is sealed with every format that holds the class.
    #[must_use]
    pub const fn unicode(&self) -> Option<Unicode> {
        match self {
            Self::Letter | Self::Symbol | Self::Mark | Self::UnicodePunctuation => Some(Unicode::V15_1),
            Self::Digit | Self::Space | Self::Punctuation | Self::LineBreak | Self::Tab => None,
        }
    }
}
