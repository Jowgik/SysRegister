//! What every class of kind that states facts describes: its attributes, each with its mark.

use crate::mods::{Change, Shifted, shift_by};
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// A kind that describes facts by attribute, each with its mark: every class of kind that states facts. The one home of the check
/// that a stated attribute is one the kind describes (`describes`).
pub trait Describes {
    /// The attributes the kind describes, each with its mark.
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity>;

    /// Whether the fact of `attribute` is sensitive, when the kind describes the attribute: one keyed read of `described`.
    fn mark(&self, attribute: Uuid) -> Option<Sensitivity> {
        self.described().get(&attribute).cloned()
    }

    /// The attributes the kind describes, in order.
    fn attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.described().keys().copied()
    }

    /// Each stated attribute is one the kind describes.
    ///
    /// # Errors
    /// `AttributeNotInKind`.
    fn describes<'a>(&self, stated: impl IntoIterator<Item = &'a Uuid>) -> Result<(), Refusal> {
        if stated.into_iter().all(|attribute| self.described().contains_key(attribute)) { Ok(()) } else { Err(Refusal::AttributeNotInKind) }
    }

    /// What the facts a mod's kind (`self`) describes do to those of `base`: a fact `base` lacks adds, one dropped tightens, and one
    /// marked the other way tightens and loosens. The one home of the rule, for every class of kind.
    fn marks_shift(&self, base: &Self) -> BTreeSet<Change>
    where
        Self: Sized,
    {
        let (mine, theirs) = (self.described(), base.described());
        let mut shift = shift_by([]);
        if mine.keys().any(|attribute| !theirs.contains_key(attribute)) {
            shift.make(Change::Adds);
        }
        if theirs.keys().any(|attribute| !mine.contains_key(attribute)) {
            shift.make(Change::Tightens);
        }
        if theirs.iter().any(|(attribute, mark)| mine.get(attribute).is_some_and(|now| now != mark)) {
            shift.make(Change::Tightens);
            shift.make(Change::Loosens);
        }
        shift
    }
}
