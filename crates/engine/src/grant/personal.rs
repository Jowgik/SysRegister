//! Which arguments of a call are personal data.

use crate::grant::naming::Naming;
use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::operations::Source;

/// Which arguments of a call are personal data, decided from the kind the wall holds: the stored command seals those and no other
/// (design.md section 10), so a call whose arguments are no personal data reads back with the hash it ran with. A value is named by
/// where the call gives it (`Source`): an argument by its parameter, or a field of a list's items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Personal<'k> {
    /// The wall holds the kind at the version called: its personal values are those its steps, or the steps of a kind it calls, bind to
    /// a sensitive attribute.
    Held(BTreeMap<Source<'k>, BTreeSet<Uuid>>),
    /// The wall does not hold the kind at the version called, so no step says which argument is personal: all of them are.
    Unheld,
}

impl Personal<'_> {
    /// Whether the value given at `source` is personal data.
    pub(crate) fn holds(&self, source: &Source<'_>) -> bool {
        match self {
            Self::Held(sources) => sources.contains_key(source),
            Self::Unheld => true,
        }
    }

    /// The fact attribute that owns the personal value given at `source`, when the kind binds it to a sensitive attribute: the first
    /// sorted attribute, so its wall-owned key is erased by a wall erasure naming that fact.
    pub(crate) fn owner(&self, source: &Source<'_>) -> Option<Uuid> {
        match self {
            Self::Held(sources) => sources.get(source).and_then(|attributes| attributes.first().copied()),
            Self::Unheld => None,
        }
    }
}

impl Naming {
    /// The values of the call that are personal data: those the held kind's steps, and the steps of every kind it calls, bind to an
    /// attribute in `sensitive`, the one set the facts are sealed by (`WallKinds::sensitive_attributes`). A call of a kind the wall does
    /// not hold at that version has no steps to read, so every argument of it is personal (`Personal::Unheld`).
    pub(crate) fn personal<'k>(&self, kinds: &'k WallKinds, sensitive: &BTreeSet<Uuid>) -> Personal<'k> {
        match self.chain(kinds).and_then(|chain| chain.stated().map_err(crate::kind_rules::refusal::Rule::Unit)) {
            Ok(stated) => {
                let marked = stated.into_iter().map(|(source, attributes)| (source, attributes.intersection(sensitive).copied().collect::<BTreeSet<Uuid>>()));
                Personal::Held(marked.filter(|(_source, attributes)| !attributes.is_empty()).collect())
            }
            Err(_not_held) => Personal::Unheld,
        }
    }
}
