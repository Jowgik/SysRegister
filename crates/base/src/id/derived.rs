//! The id a seed gives at a time.

use super::checked::checked;
use super::held_time::MICROS_PER_MILLI;
use crate::leaf::{Domain, Field};
use crate::refusal::Refusal;
use uuid::{Builder, Uuid};

/// The most milliseconds a version 7 id's time field holds: it is 48 bits (RFC 9562, section 5.7), so the builder would cut a
/// later time to its low 48 bits and give a later time the id of an earlier one.
const MILLIS_MOST: u64 = 0xFFFF_FFFF_FFFF;

/// The id a unit's own seed gives at `micros`: a version 7 whose time field is that time and whose random bits are the
/// seed's first ten bytes, so the same seed at the same time gives the same id. The version and variant bits are set by the
/// uuid library's builder and checked by `checked`; no caller writes them.
///
/// # Errors
/// `ClockBeforeEpoch` when `micros` is before 1970; `ClockBeyondRange` when its milliseconds do not fit the id's 48-bit time
/// field (after the year 10889); `IdNotVersion7` if the built id is not one.
pub fn derive(seed: [u8; 32], micros: i64) -> Result<Uuid, Refusal> {
    let [r0, r1, r2, r3, r4, r5, r6, r7, r8, r9, ..] = seed;
    let millis = u64::try_from(micros.div_euclid(MICROS_PER_MILLI)).map_err(|_before_epoch| Refusal::ClockBeforeEpoch)?;
    if millis > MILLIS_MOST {
        return Err(Refusal::ClockBeyondRange);
    }
    checked(Builder::from_unix_timestamp_millis(millis, &[r0, r1, r2, r3, r4, r5, r6, r7, r8, r9]).into_uuid())
}

/// The id the seed `tag` and `fields` give at `micros`: the leaf of the tag and the fields in the action domain, through
/// `derive`. The one home of every id the engine derives from what an act holds: an action's, an act node's, a begun node's
/// and a started unit's.
///
/// # Errors
/// `FieldTooLong` for a field the leaf does not take; as `derive`.
pub fn derived(tag: &str, fields: &[Field<'_>], micros: i64) -> Result<Uuid, Refusal> {
    let seed: Vec<Field<'_>> = [Field::Text(tag.into())].into_iter().chain(fields.iter().cloned()).collect();
    derive(Domain::Action.leaf(&seed)?, micros)
}
