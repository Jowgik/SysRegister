//! The log of the units a wall's refused moves name (design.md 4.7, E5): a chain of its own beside the wall's blocks, one block for each
//! refusal that names units, numbered from 1 by itself. It is made, linked, signed, anchored and verified by the code the wall's blocks
//! are (`Tip::seal`, `Chain`, `Head`, `SignedHead`, the head store), under an id of its own, so it has no second rule and no second store.
//!
//! The id is what keeps the two apart. A head and its signature hold the id they are of, so a head of the log is never read as the wall's
//! and the wall's never as the log's (`OfAnotherWall`), and the head store lists the log's heads under the log's id, where a build that
//! knows no such log never looks. The wall's own blocks count nothing of it, so that build finds every count, root and head it wrote.

use crate::refusal::Refusal;
use base::id::{self, Uuid};
use base::leaf::Field;

/// What the log's id is derived under: given once and never changed, since every signed head of a log holds the id it gives.
const TAG: &str = "jowgik.refusal-units-log.1";

/// The id the log of `wall` is chained, signed and anchored under: derived from the wall's id alone, at the time the wall's id holds, so
/// every reader of the wall finds it and none stores it.
///
/// # Errors
/// The abstract unit's refusal of the derivation.
pub fn log_of(wall: Uuid) -> Result<Uuid, Refusal> {
    Ok(id::derived(TAG, &[Field::Id(wall)], id::micros(wall)?)?)
}
