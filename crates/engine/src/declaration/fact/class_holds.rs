//! Whether a character is of a class.

use super::class::Class;
use crate::declaration::letter::is_letter;
use crate::declaration::mark::is_mark;
use crate::declaration::punctuation::is_punctuation;
use crate::declaration::symbol::is_symbol;

impl Class {
    /// Whether `character` is of this class.
    #[must_use]
    pub fn holds(&self, character: char) -> bool {
        match self {
            Self::Digit => character.is_ascii_digit(),
            Self::Letter => is_letter(character),
            Self::Space => character == ' ',
            Self::Punctuation => character.is_ascii_punctuation(),
            Self::LineBreak => character == '\n',
            Self::Tab => character == '\t',
            Self::Symbol => is_symbol(character),
            Self::Mark => is_mark(character),
            Self::UnicodePunctuation => is_punctuation(character),
        }
    }
}
