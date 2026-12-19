//! Which arguments of a call are personal data.

use crate::grant::naming::Naming;
use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::operations::Bound;

/// Which arguments of a call are personal data, decided from the kind the wall holds: the stored command seals those and no other
/// (design.md section 10), so a call whose arguments are no personal data reads back with the hash it ran with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Personal<'k> {
    /// The wall holds the kind at the version called: its personal arguments are the parameters its steps bind to a sensitive attribute.
    Held(BTreeSet<&'k str>),
    /// The wall does not hold the kind at the version called, so no step says which argument is personal: all of them are.
    Unheld,
}

impl Personal<'_> {
    /// Whether the argument `argument` is personal data.
    pub(crate) fn holds(&self, argument: &str) -> bool {
        match self {
            Self::Held(parameters) => parameters.contains(argument),
            Self::Unheld => true,
        }
    }
}

impl Naming {
    /// The arguments of the call that are personal data: the parameters the held kind's steps bind to an attribute in `sensitive`, the
    /// one set the facts are sealed by (`WallKinds::sensitive_attributes`). A call of a kind the wall does not hold at that version has
    /// no steps to read, so every argument of it is personal (`Personal::Unheld`).
    pub(crate) fn personal<'k>(&self, kinds: &'k WallKinds, sensitive: &BTreeSet<Uuid>) -> Personal<'k> {
        match self.held(kinds) {
            Ok(held) => {
                let mut parameters: BTreeSet<&'k str> = BTreeSet::new();
                for step in held.steps() {
                    let bound: &[(Uuid, String)] = match step {
                        Bound::Start { facts, .. } | Bound::Join { facts, .. } | Bound::State { facts, .. } | Bound::Retract { facts, .. } => facts,
                        Bound::Path { .. } | Bound::Leave { .. } => &[],
                    };
                    for (attribute, parameter) in bound {
                        if sensitive.contains(attribute) {
                            let _new = parameters.insert(parameter.as_str());
                        }
                    }
                }
                Personal::Held(parameters)
            }
            Err(_not_held) => Personal::Unheld,
        }
    }
}
