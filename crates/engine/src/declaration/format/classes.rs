//! Stating a format by its classes.

use super::every_bit::every_bit;
use crate::declaration::fact::class::Class;
use crate::declaration::refusal::FactRefusal as Refusal;
use std::collections::BTreeSet;

/// The format of every class: the bits walked from the lowest through the one numbering (`Class::from_number`, a match with
/// no catch-all arm) until a bit names no class, so no list of the classes is stored (ban 19).
#[must_use]
pub fn every() -> BTreeSet<Class> {
    every_bit().map(Class::from_number).take_while(Result::is_ok).flatten().collect()
}

/// The format of the four classes the engine named first (digit, letter, space and ASCII punctuation, bits 1 to 8): the format
/// the engine's own declarations are sealed with (a wall's state, `contract::state::declared`; the carried facts,
/// `Carried::built_in`). They name it and not `every`, so a class added later moves no byte of a declaration the engine already
/// sealed, and the SDKs' copy of the state declaration (the four classes) stays the engine's.
#[must_use]
pub fn first() -> BTreeSet<Class> {
    BTreeSet::from([Class::Digit, Class::Letter, Class::Space, Class::Punctuation])
}

/// The format of the classes `classes`, each once.
///
/// # Errors
/// `LimitsMissing` for no class.
pub fn of(classes: impl IntoIterator<Item = Class>) -> Result<BTreeSet<Class>, Refusal> {
    let classes: BTreeSet<Class> = classes.into_iter().collect();
    if classes.is_empty() { Err(Refusal::LimitsMissing) } else { Ok(classes) }
}
