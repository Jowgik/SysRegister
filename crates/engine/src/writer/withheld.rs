//! Withholds a sensitive state from what a refused move names.

use crate::kind_rules::act_plan::{Pinning, Standing};
use crate::kind_rules::kinds::{Held, HeldKind, HeldState, StateOf};
use crate::kind_rules::suggest::{Breaks, Said, Suggestion};
use crate::memory::Memory;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;

/// What says whether a state is sensitive while a move to `moved` is named: the version moved to, and the attributes the kinds in force
/// mark, read once for every unit the refusal names.
#[derive(Debug)]
pub struct Withholding<'a> {
    memory: &'a Memory,
    moved: &'a Held,
    marked: BTreeSet<Uuid>,
}

impl<'a> Withholding<'a> {
    /// The marks of the kinds `memory` holds in force and of `moved`, the version moved to.
    pub(super) fn of(memory: &'a Memory, moved: &'a Held) -> Self {
        Self { memory, moved, marked: memory.kinds().sensitive_attributes() }
    }

    /// `suggestion` with no sensitive state in it: what is named is recorded, and a sensitive value is stored only as ciphertext
    /// (design.md section 10). A state is sensitive when the version of the unit or node that stands in it, the version moved to or any
    /// kind in force marks its attribute. Where the case has a place for a withheld state it says so; a case that counts by states is
    /// given as the version's own refusal, which names none.
    ///
    /// # Errors
    /// The refusal of the kind a unit or a node is held to.
    pub(super) fn said(&self, suggestion: &Suggestion) -> Result<Suggestion, Refusal> {
        let at = suggestion.unit();
        let breaks = match suggestion.breaks().clone() {
            Breaks::StateNotNamed { attribute, state: _, named, reachable } if self.sensitive(at)? => Breaks::StateNotNamed { attribute, state: Said::Withheld, named, reachable },
            Breaks::NodeStateNotNamed { attribute, state: _, named } if self.sensitive(at)? => Breaks::NodeStateNotNamed { attribute, state: Said::Withheld, named },
            Breaks::MemberStateNotNamed { member, state: _, named } if self.sensitive(member)? => Breaks::MemberStateNotNamed { member, state: Said::Withheld, named },
            Breaks::NodeHoldsOutsideLimit { .. } if self.counted(at)? => Breaks::Refused(KindRefusal::NodeSizeWrong),
            Breaks::MemberInOutsideLimit { .. } if self.counted(at)? => Breaks::Refused(KindRefusal::MemberDegreeWrong),
            plain @ (Breaks::StateNotNamed { .. }
            | Breaks::NodeStateNotNamed { .. }
            | Breaks::MemberStateNotNamed { .. }
            | Breaks::NodeHoldsOutsideLimit { .. }
            | Breaks::MemberInOutsideLimit { .. }
            | Breaks::PairRepeated
            | Breaks::NodesAlike
            | Breaks::RuleNotHeld(_)
            | Breaks::FactValueRepeated { .. }
            | Breaks::Refused(_)
            | Breaks::KindRetired { .. }) => plain,
        };
        Ok(Suggestion::of(at, breaks))
    }

    /// Whether the state of the node `node`, or of a member of it, is sensitive: a count over them names both states.
    fn counted(&self, node: Uuid) -> Result<bool, Refusal> {
        if self.sensitive(node)? {
            return Ok(true);
        }
        for member in self.memory.members_of(node, self.moved.name()) {
            if self.sensitive(member)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the state of `unit`, a unit or a node, is sensitive.
    fn sensitive(&self, unit: Uuid) -> Result<bool, Refusal> {
        match self.memory.pin_of(unit) {
            Pinning::Under(pin) => {
                let held = self.memory.kinds().resolved(&pin).map_err(Refusal::Kind)?;
                Ok(match held.state() {
                    StateOf::By(attribute) => self.marked.contains(&attribute) || [held.mark(attribute), self.moved.mark(attribute)].contains(&Some(Sensitivity::Sensitive)),
                    StateOf::Stateless => false,
                })
            }
            Pinning::GrantNode | Pinning::UnknownUnit => Ok(false),
        }
    }
}
