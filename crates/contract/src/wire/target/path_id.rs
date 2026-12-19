//! Reads the id a path names.

use crate::refusal::Refusal;
use base::id::{self, Uuid};

/// The id a path names.
///
/// # Errors
/// The abstract unit's refusal of an id.
pub fn path_id(text: &str) -> Result<Uuid, Refusal> {
    Ok(id::parse(text)?)
}
