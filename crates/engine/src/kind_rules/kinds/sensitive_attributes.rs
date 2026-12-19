//! Lists every attribute the kinds of a wall mark sensitive.

use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::records::Sensitivity;

impl WallKinds {
    /// The attributes the kinds in force mark sensitive, one set across every kind: the write path seals a fact of any of them
    /// (design.md section 10). A mark is a property of a kind, so an attribute one kind marks and another does not is sealed,
    /// never stored plain by the kind that leaves it unmarked.
    #[must_use]
    pub fn sensitive_attributes(&self) -> BTreeSet<Uuid> {
        let mut sensitive = BTreeSet::new();
        for kept in self.in_force.values() {
            let held = &kept.held;
            for attribute in held.named_attributes() {
                if held.mark(attribute) == Some(Sensitivity::Sensitive) {
                    let _new = sensitive.insert(attribute);
                }
            }
        }
        sensitive
    }
}
