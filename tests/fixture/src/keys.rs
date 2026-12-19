//! A wall's keys as a test states them: each held key written as the record holds it, its row and, when it has ended, its end row,
//! and folded through the one door to a key set (`KeySet::of`), so a test's keys are refused for what the record's rows would be.

use base::id::{self, Uuid};
use base::mark::Read;
use trigger::key::{HeldKey, KeyEnd, KeyEndRow, KeyNamed, KeyRow, KeySet, PublicKey};
use trigger::refusal::Refusal;

/// The keys of `wall` that `held` states, each as its key row and, when it has ended, its end row, folded by `KeySet::of`.
///
/// # Errors
/// The refusals of `KeySet::of` (among them `KeyIdAmbiguous` for two keys of one id) and of a row's parse.
pub fn keys(wall: Uuid, held: &[HeldKey]) -> Result<KeySet, Refusal> {
    let mut rows: Vec<KeyRow<Read>> = Vec::with_capacity(held.len());
    let mut ends: Vec<KeyEndRow<Read>> = Vec::new();
    for key in held {
        let public = PublicKey::parse(
            |named| match named {
                KeyNamed::Origin => key.origin(),
                KeyNamed::Id => key.id(),
                KeyNamed::Agent => key.agent(),
            },
            &key.bytes(),
        )?;
        let tx = id::issue();
        rows.push(KeyRow::stored(wall, tx, public, key.validity().start())?);
        match key.validity().end() {
            KeyEnd::Open => {}
            KeyEnd::Ended(at) => ends.push(KeyEndRow::stored(wall, tx, key.id(), at)?),
        }
    }
    KeySet::of(wall, &rows, &ends)
}
