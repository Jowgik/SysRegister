//! Whether a format admits a text.

use crate::declaration::fact::class::Class;
use crate::declaration::mark::is_mark;
use std::collections::BTreeSet;

/// Whether the format admits `character`.
#[must_use]
pub fn admits(format: &BTreeSet<Class>, character: char) -> bool {
    format.iter().any(|class| class.holds(character))
}

/// Whether the format admits every character of `text`. Where the format admits letters, a combining mark that follows a
/// letter is part of it (`crate::declaration::mark`): a vowel sign or the hasanta of a Bengali name (`মুক্তা`) is a mark, not a
/// letter. A symbol, a digit or a space after a letter is no mark.
#[must_use]
pub fn admits_text(format: &BTreeSet<Class>, text: &str) -> bool {
    let letters = format.contains(&Class::Letter);
    let mut after_letter = false;
    text.chars().all(|character| {
        let in_letter = letters && (Class::Letter.holds(character) || (after_letter && is_mark(character)));
        after_letter = in_letter;
        in_letter || admits(format, character)
    })
}
