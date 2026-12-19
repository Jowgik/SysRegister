//! The key a head is written under.

use base::id::Uuid;
use seal::refusal::Refusal;
use seal::sequence;

pub(super) fn prefix(wall: Uuid) -> String {
    format!("heads/{}/", wall.hyphenated())
}

pub(super) fn object_key(wall: Uuid, number: i64) -> Result<String, Refusal> {
    let descending = i64::MAX.checked_sub(sequence::parse(number)?).ok_or(Refusal::CountBeyondRange)?;
    Ok(format!("{}{descending:019}", prefix(wall)))
}

pub(super) fn number_of(wall: Uuid, key: &str) -> Result<i64, Refusal> {
    let tail = key.strip_prefix(&prefix(wall)).ok_or(Refusal::OfAnotherWall)?;
    let descending: i64 = tail.parse().map_err(|_not_a_number| Refusal::HeadKeyUnreadable)?;
    sequence::parse(i64::MAX.checked_sub(descending).ok_or(Refusal::HeadKeyUnreadable)?)
}
