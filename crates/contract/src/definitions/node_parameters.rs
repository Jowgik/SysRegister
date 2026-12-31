//! Holds every node parameter of the file to a membership kind.

use crate::definitions::Fault;
use crate::definitions::atom_word::AtomWord;
use crate::definitions::kind_file::KindFile;
use crate::definitions::refused::Refused;
use crate::operation_def::OperationFile;
use std::collections::BTreeMap;

/// Every node a `join_into` step of `kinds` joins is typed by a membership kind, as far as the file says (ADR 0020). A kind the file does
/// not declare is the project's or nowhere, and the engine judges it where the wall holds the kinds (`UnitOfNoKindInForce`, JG1253).
///
/// # Errors
/// `JoinNodeNotMembership` for a node parameter typed by a kind of another atom, on the line of the parameter.
pub(super) fn held(kinds: &[KindFile], text: &str) -> Result<(), Refused> {
    // The file's kinds keyed by name once, and read by key below.
    let atoms: BTreeMap<&str, &AtomWord> = kinds.iter().map(|kind| (kind.name.as_str(), &kind.atom)).collect();
    for kind in kinds {
        for (node, of) in kind.operation.iter().flat_map(OperationFile::nodes_joined) {
            match atoms.get(of.as_str()) {
                Some(AtomWord::Membership) | None => {}
                Some(AtomWord::Entity | AtomWord::Agent | AtomWord::Transaction | AtomWord::Operation | AtomWord::Trigger) => {
                    return Err(Refused::new(Fault::JoinNodeNotMembership, 1, &format!("kinds.{}.parameters.{node}", kind.name)).lined(text, &[&kind.name, "parameters", node.as_str()]));
                }
            }
        }
    }
    Ok(())
}
