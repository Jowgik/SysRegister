//! Declares the attributes the front states.

use crate::refusal::Refusal;
use base::id::Uuid;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::format;
use engine::declaration::refusal::FactRefusal;

/// The declaration of the text attribute `attribute` with the widest length a text takes: no length below 0 or above the abstract
/// unit's own limit (`base::text::LIMIT`), and the four classes every wall's state was sealed with (`format::first`), so a class
/// added later changes no founding act's bytes.
///
/// # Errors
/// `LimitOutOfType` when the limit is beyond what a stated limit holds; the engine's refusal of the declaration.
pub fn declared(attribute: Uuid) -> Result<FactDeclaration, Refusal> {
    let longest = i64::try_from(base::text::LIMIT).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    Ok(FactDeclaration::of(attribute, &StatedLimits::text(0, longest, format::first()))?)
}

/// The declaration of the attribute `attribute` whose facts are ids: bytes of exactly an id's length, so an id is stated as the id
/// it is and never as its text.
///
/// # Errors
/// `LimitOutOfType` when an id's length is beyond what a stated limit holds; the engine's refusal of the declaration.
pub fn declared_id(attribute: Uuid) -> Result<FactDeclaration, Refusal> {
    let length = i64::try_from(Uuid::nil().as_bytes().len()).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    Ok(FactDeclaration::of(attribute, &StatedLimits::bytes(length, length))?)
}

/// The declaration of the attribute `attribute` whose fact is a secret: bytes of exactly `secret::BYTES`, the length of a seed.
///
/// # Errors
/// `LimitOutOfType` when a seed's length is beyond what a stated limit holds; the engine's refusal of the declaration.
pub fn declared_secret(attribute: Uuid) -> Result<FactDeclaration, Refusal> {
    let length = i64::try_from(crate::secret::BYTES).map_err(|_beyond_i64| Refusal::from(FactRefusal::LimitOutOfType))?;
    Ok(FactDeclaration::of(attribute, &StatedLimits::bytes(length, length))?)
}
