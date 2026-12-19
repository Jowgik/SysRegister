//! Finds the wall's head at a date.

use super::commit::Commit;

/// The number of the head at `date`: the highest block number whose commit time is at or before `date`, never the tip; none when
/// no block was committed at or before it (design/as-of.md 30, "the last block whose commit time is at or before T, never the
/// tip").
#[must_use]
pub fn head_at(committed: impl IntoIterator<Item = Commit>, date: i64) -> Option<i64> {
    let mut head: Option<i64> = None;
    for Commit { sequence, time } in committed {
        if time <= date && head.is_none_or(|held| sequence > held) {
            head = Some(sequence);
        }
    }
    head
}
