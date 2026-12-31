//! The keys a claim is proven against.

use super::held_key::HeldKey;
use super::key_end::KeyEnd;
use super::key_end_row::KeyEndRow;
use super::key_row::KeyRow;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// The keys a claim is proven against: the wall they prove for, the one source of the wall a proof is checked for
/// (`Received::verify`), and its origins' keys, each held under the id it holds, so a proof names one key or none and the key
/// found under a proof's key id is the key of that id. No map pairs an id with a key here. Both fields are private and the set
/// is made only by `set` and `fold`, so no key id is held twice and no key is dropped unseen.
#[derive(Debug, Clone)]
pub struct KeySet {
    wall: Uuid,
    keys: BTreeSet<HeldKey>,
}

impl KeySet {
    /// The keys of `wall` the rows hold, each valid from its start until its end row's time, or with no end: the one way a set of
    /// keys is made from the record.
    ///
    /// # Errors
    /// `KeyOfAnotherWall` when a row or an end is of another wall; `KeyIdAmbiguous` when two rows hold one key id or two ends
    /// name one key; `KeyUnknown` when an end names no key of the rows; `KeyEndsBeforeStart` when an end is at or before its
    /// key's start.
    pub fn of<M>(wall: Uuid, rows: &[KeyRow<M>], ends: &[KeyEndRow<M>]) -> Result<Self, Refusal> {
        if rows.iter().any(|row| row.wall != wall) || ends.iter().any(|end| end.wall != wall) {
            return Err(Refusal::KeyOfAnotherWall);
        }
        let mut ended: BTreeMap<Uuid, i64> = BTreeMap::new();
        for end in ends {
            if ended.insert(end.key, end.at).is_some() {
                return Err(Refusal::KeyIdAmbiguous);
            }
        }
        let mut keys = Vec::with_capacity(rows.len());
        for row in rows {
            let end = match ended.remove(&row.public.id) {
                Some(at) => KeyEnd::Ended(at),
                None => KeyEnd::Open,
            };
            keys.push(HeldKey::new(row.public.clone(), row.start, end)?.with_meta(row.meta.clone()));
        }
        if ended.is_empty() { Self::held(wall, keys) } else { Err(Refusal::KeyUnknown) }
    }

    /// Outside keys of `wall` held as a set: the body of `of`, never a door of its own.
    ///
    /// # Errors
    /// `KeyIdAmbiguous` when two of the keys hold one id.
    fn held(wall: Uuid, keys: Vec<HeldKey>) -> Result<Self, Refusal> {
        let mut held = BTreeSet::new();
        for key in keys {
            if !held.insert(key) {
                return Err(Refusal::KeyIdAmbiguous);
            }
        }
        Ok(Self { wall, keys: held })
    }

    /// The wall the keys prove for.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The key of the set that holds this id, read by its key in the set's ordered keys (no walk over them).
    ///
    /// # Errors
    /// `KeyUnknown` when none of the keys holds it.
    pub fn named(&self, id: Uuid) -> Result<&HeldKey, Refusal> {
        self.keys.get(&id).ok_or(Refusal::KeyUnknown)
    }

    /// Whether a key of the set holds this id.
    #[must_use]
    pub fn holds(&self, id: Uuid) -> bool {
        self.keys.contains(&id)
    }

    /// Whether a key of the set holds the same public bytes as `public` for another agent than its own: one key never signs for
    /// two agents.
    #[must_use]
    pub fn holds_public_for_another(&self, public: &crate::key::PublicKey) -> bool {
        self.keys.iter().any(|key| key.bytes() == public.bytes() && key.agent() != public.agent())
    }

    /// Whether a key of the set that signs as another agent than `agent` has no end: read over the set's own keys, so a wall whose
    /// every other key ended answers false.
    #[must_use]
    pub fn others_stand(&self, agent: Uuid) -> bool {
        self.keys.iter().any(|key| key.agent() != agent && matches!(key.validity().end(), KeyEnd::Open))
    }

    /// The set of the same wall without the keys `held_out` names: a key a failing act began or ended proves nothing until
    /// it is restored (design.md section 11). The set drops only the keys named, so its wall and every other key stay.
    #[must_use]
    pub fn without(self, held_out: impl Fn(Uuid) -> bool) -> Self {
        let Self { wall, mut keys } = self;
        keys.retain(|key| !held_out(key.id()));
        Self { wall, keys }
    }
}
