//! Holds a graph read's tree to the kinds its wall holds.

use super::bounded::Bounded;
use super::tree::{NodeHop, Tree, UnitBranch, UnitHop};
use crate::refusal::Refusal;
use engine::kind_rules::kinds::held::Held;
use engine::kind_rules::kinds::held_kind::HeldKind;
use unit::membership::Membership;

/// A tree under the read ceiling whose every kind, fact and hop the wall's kinds in force declare: made only by `Bounded::declared`,
/// the one tree a graph read walks, so no row is read for a tree its wall's kinds refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    tree: Tree,
    /// The most rows the tree could answer (`Bounded::rows`).
    rows: usize,
}

impl Declared {
    /// The tree.
    #[must_use]
    pub const fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The most rows the tree could answer, at most the ceiling's.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }
}

/// The unit kind named `name`: an entity or agent kind in force.
fn unit_kind<'k>(in_force: &impl Fn(&str) -> Option<&'k Held>, name: &str) -> Result<&'k Held, Refusal> {
    let held = in_force(name).ok_or(Refusal::GraphKindUndeclared)?;
    match held {
        Held::Entity(_) | Held::Agent(_) => Ok(held),
        Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Err(Refusal::GraphKindUndeclared),
    }
}

/// The membership kind named `name`, in force.
fn node_kind<'k>(in_force: &impl Fn(&str) -> Option<&'k Held>, name: &str) -> Result<&'k Membership, Refusal> {
    match in_force(name).ok_or(Refusal::GraphKindUndeclared)? {
        Held::Membership(version) => Ok(version.body()),
        Held::Entity(_) | Held::Agent(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Err(Refusal::GraphKindUndeclared),
    }
}

/// The branch under units of the kind `held`: each fact one the kind declares, each hop one its kinds admit.
fn units<'k>(in_force: &impl Fn(&str) -> Option<&'k Held>, held: &Held, branch: &UnitBranch) -> Result<(), Refusal> {
    let named = held.named_attributes();
    if !branch.facts().iter().all(|fact| named.contains(fact)) {
        return Err(Refusal::GraphFactUndeclared);
    }
    for hop in branch.hops() {
        match hop {
            UnitHop::Nodes { kind, branch: below, .. } => {
                let node = node_kind(in_force, kind)?;
                node.admits_kind(held.name()).map_err(|_not_member| Refusal::GraphHopUndeclared)?;
                nodes(in_force, node, below)?;
            }
            UnitHop::Versions { .. } | UnitHop::AsOf { .. } => {}
        }
    }
    Ok(())
}

/// The branch under nodes of the membership kind `node`: each hop's kind one the node kind admits as a member.
fn nodes<'k>(in_force: &impl Fn(&str) -> Option<&'k Held>, node: &Membership, branch: &[NodeHop]) -> Result<(), Refusal> {
    for hop in branch {
        match hop {
            NodeHop::Members { kind, branch: below, .. } => {
                let member = unit_kind(in_force, kind)?;
                node.admits_kind(kind).map_err(|_not_member| Refusal::GraphHopUndeclared)?;
                units(in_force, member, below)?;
            }
            NodeHop::Inner { kind, branch: below, .. } => {
                let nested = node_kind(in_force, kind)?;
                node.admits_kind(kind).map_err(|_not_member| Refusal::GraphHopUndeclared)?;
                nodes(in_force, nested, below)?;
            }
        }
    }
    Ok(())
}

impl Bounded {
    /// The tree held to the kinds the wall holds in force, `in_force` giving the version of each name (`WallKinds::in_force`): every
    /// kind named is in force and of the class its place takes (an entity or agent kind for units, a membership kind for nodes), every
    /// fact named is one the kind at its place declares, and every hop is one the kinds at its place admit (a node kind that admits the
    /// unit's or the inner node's kind as a member). Nothing is read.
    ///
    /// # Errors
    /// `GraphKindUndeclared`, `GraphFactUndeclared` or `GraphHopUndeclared`, for the first place that breaks.
    pub fn declared<'k>(self, in_force: impl Fn(&str) -> Option<&'k Held>) -> Result<Declared, Refusal> {
        match &self.tree {
            Tree::Unit { kind, branch, .. } | Tree::Kind { kind, branch, .. } => units(&in_force, unit_kind(&in_force, kind)?, branch)?,
            Tree::Node { kind, branch, .. } => nodes(&in_force, node_kind(&in_force, kind)?, branch)?,
        }
        Ok(Declared { tree: self.tree, rows: self.rows })
    }
}
