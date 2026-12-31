//! Holds every link of the file to the kinds it names.

use crate::definitions::Fault;
use crate::definitions::atom_word::AtomWord;
use crate::definitions::kind_file::KindFile;
use crate::definitions::refused::Refused;
use std::collections::{BTreeMap, BTreeSet};

/// Every link of `kinds` held to the file: written by an entity kind alone, naming a target that is an entity or an agent kind of the
/// file, a node kind that is a membership kind of the file naming both kinds among its member kinds, and a field that is no fact of
/// the kind.
///
/// # Errors
/// `ShapeWrong` for links on a kind that is no entity; `LinkFieldIsFact`, `LinkTargetUnknown`, `LinkNodeKindUnknown`,
/// `LinkNodeKindMembers`, each on the line of the field it names.
pub(crate) fn held(kinds: &[KindFile], text: &str) -> Result<(), Refused> {
    // The file's kinds keyed by name once, and read by key below.
    let named: BTreeMap<&str, &KindFile> = kinds.iter().map(|each| (each.name.as_str(), each)).collect();
    for kind in kinds {
        // The names of the kind's facts, keyed once.
        let facts: BTreeSet<&str> = kind.facts.iter().map(|fact| fact.name.as_str()).collect();
        let mut links = kind.link_files().peekable();
        if links.peek().is_some() && kind.atom != AtomWord::Entity {
            return Err(Refused::new(Fault::ShapeWrong, 1, &format!("kinds.{}.links", kind.name)).lined(text, &[&kind.name, "links"]));
        }
        let mut shapes: BTreeSet<(&str, &str)> = BTreeSet::new();
        for link in links {
            let path = format!("kinds.{}.links.{}", kind.name, link.field);
            let refused = |fault: Fault, member: &str| Refused::new(fault, 1, &format!("{path}.{member}")).lined(text, &[&kind.name, &link.field, member]);
            if facts.contains(link.field.as_str()) {
                return Err(Refused::new(Fault::LinkFieldIsFact, 1, &path).lined(text, &[&kind.name, "links", &link.field]));
            }
            if !named.get(link.kind.as_str()).is_some_and(|other| other.atom == AtomWord::Entity || other.atom == AtomWord::Agent) {
                return Err(refused(Fault::LinkTargetUnknown, "kind"));
            }
            let node = named.get(link.through.as_str()).filter(|other| other.atom == AtomWord::Membership);
            let Some(membership) = node.and_then(|node| node.membership.as_ref()) else {
                return Err(refused(Fault::LinkNodeKindUnknown, "through"));
            };
            let members = membership.member_kinds();
            if !(members.contains(&kind.name) && members.contains(&link.kind)) {
                return Err(refused(Fault::LinkNodeKindMembers, "through"));
            }
            if !membership.node_states().contains(&link.state) {
                return Err(refused(Fault::LinkNodeStateUnknown, "state"));
            }
            // The node holds no field name (founder-rulings.md#place, 2026-11-11: "kinds connect by nodes"), so a read tells the links of a
            // kind apart by the kind of the linked unit and the kind of the node.
            if !shapes.insert((link.kind.as_str(), link.through.as_str())) {
                return Err(refused(Fault::LinkAmbiguous, "through"));
            }
        }
    }
    Ok(())
}
