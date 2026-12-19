//! What a mod does to a membership kind.

use crate::membership::{Duplicates, Membership, Pairs};
use crate::mods::against::Against;
use crate::mods::change::Change;
use crate::mods::shifted::{Shifted, shift_by};
use crate::mods::shifts::Shifts;
use crate::records::Describes;
use std::collections::BTreeSet;

impl Shifts for Membership {
    fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let new_node_states = !self.node_states().is_subset(base.node_states());
        let new_member_states = !self.member_states().is_subset(base.member_states());
        let dropped = !base.node_states().is_subset(self.node_states()) || !base.member_states().is_subset(self.member_states());
        let mut counts = shift_by([]);
        for node in base.node_states() {
            for member in base.member_states() {
                if let (Some((old_node, old_member)), Some((new_node, new_member))) = (base.rule(node, member), self.rule(node, member)) {
                    for (new, old) in [(&new_node, &old_node), (&new_member, &old_member)] {
                        counts = counts.joined(Against::of(new, old).shift());
                    }
                }
            }
        }
        let paired = match (base.pairs(), self.pairs()) {
            (Pairs::Any, Pairs::Once) => shift_by([Change::Tightens]),
            (Pairs::Once, Pairs::Any) => shift_by([Change::Loosens]),
            (Pairs::Any, Pairs::Any) | (Pairs::Once, Pairs::Once) => shift_by([]),
        };
        let duplicated = match (base.duplicates(), self.duplicates()) {
            (Duplicates::Allowed, Duplicates::Refused) => shift_by([Change::Tightens]),
            (Duplicates::Refused, Duplicates::Allowed) => shift_by([Change::Loosens]),
            (Duplicates::Allowed, Duplicates::Allowed) | (Duplicates::Refused, Duplicates::Refused) => shift_by([]),
        };
        let mut shift = shift_by([]);
        if new_node_states || new_member_states {
            shift.make(Change::Adds);
        }
        if dropped {
            shift.make(Change::Tightens);
        }
        if base.direction() != self.direction() {
            shift.make(Change::Tightens);
            shift.make(Change::Loosens);
        }
        if !self.node_rules().within(base.node_rules()) {
            shift.make(Change::Tightens);
        }
        if !base.node_rules().within(self.node_rules()) {
            shift.make(Change::Loosens);
        }
        shift.joined(counts).joined(paired).joined(duplicated).joined(self.marks_shift(base))
    }
}
