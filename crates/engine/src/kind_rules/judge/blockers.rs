//! Finds every unit or node of the wall that breaks a version of a kind.

use crate::kind_rules::act_plan::{ActPlan, Standing};
use crate::kind_rules::judge::judging::Judging;
use crate::kind_rules::kinds::{Held, HeldKind, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use base::id::Uuid;
use record::start::Under;
use std::collections::BTreeMap;

impl WallKinds {
    /// The units and the nodes of the wall that break the version `held` of the kind named `name`: each unit in a state the version
    /// does not name, and each node of a membership kind whose members the version's design does not admit as they stand, in the order
    /// of their ids, judged at `time`, the move's own. A unit of another kind never breaks it.
    ///
    /// # Errors
    /// The refusal that stops a unit's or a node's state being read (`Held::unnamed`, `ActPlan::node_now`), carried whole: a unit or a
    /// node whose state cannot be read is never counted as one that blocks.
    pub(super) fn blockers(&self, held: &Held, name: &str, standing: &impl Standing, time: i64) -> Result<Vec<Suggestion>, Rule> {
        let mut found: Vec<Suggestion> = match held {
            Held::Entity(_) | Held::Agent(_) => {
                let mut stuck = Vec::new();
                for broken in held.unnamed(name, standing)? {
                    let left = self.in_force(name).ok_or(Rule::UnitOfNoKindInForce)?;
                    stuck.push(Suggestion::of(broken.unit, Breaks::state_of(left, held, broken.attribute, &broken.state)));
                }
                // A unit also breaks the version moved to when a balance it holds is in a measure the version drops or on a side the
                // version refuses, when it states a fact the version no longer describes, or when it breaks a rule the version declares
                // (design.md 4.7: "a move, or a new version, is refused while any unit or node breaks it"). Its state and unique facts
                // are read above, so this reads only what those do not.
                for unit in standing.units_pinned(name) {
                    if let Some(breaks) = self.held_breaks(held, unit, standing, time)? {
                        stuck.push(Suggestion::of(unit, breaks));
                    }
                }
                // A version that declares a unique fact, or changes its comparison, breaks every unit of the kind that holds a
                // value another holds under the version moved to (design.md 4.7: "refused while any unit ... breaks it").
                stuck.extend(self.unique_breaks(held, name, standing)?);
                stuck.sort_by_key(Suggestion::unit);
                stuck.dedup_by(|one, other| one.unit() == other.unit());
                stuck
            }
            Held::Membership(kind) => {
                let pin = Under::of(name, held.version())?;
                let nodes = standing.nodes_pinned(name);
                let mut read: BTreeMap<Uuid, unit::membership::Node> = BTreeMap::new();
                let mut states: BTreeMap<Uuid, String> = BTreeMap::new();
                for (node, members) in &nodes {
                    let _first = read.insert(*node, ActPlan::node_now(standing, self, kind.body().state(), *node, members)?);
                    for member in members {
                        let _state = states.insert(*member, ActPlan::state_of_now(standing, self, *member)?);
                    }
                }
                let mut broken: Vec<(Uuid, unit::refusal::Refusal)> = Vec::new();
                for (node, now) in &read {
                    broken.extend(held.broken_by(&pin, BTreeMap::from([(*node, now.clone())]), time)?);
                }
                // Each node alone breaks the version, or none does and the nodes together do (a pair or a member set held twice).
                let together = broken.is_empty();
                if together {
                    broken = held.broken_by(&pin, read.clone(), time)?;
                }
                let mut stuck = Vec::new();
                for (node, refusal) in broken {
                    let left = self.in_force(name).ok_or(Rule::UnitOfNoKindInForce)?;
                    let considered = if together { read.clone() } else { BTreeMap::from([(node, read.get(&node).ok_or(Rule::NodeStateUnreadable)?.clone())]) };
                    stuck.push(Suggestion::of(node, Breaks::of_node(refusal, node, &considered, &states, kind.body(), left, held)));
                }
                stuck
            }
            Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Vec::new(),
        };
        found.sort_by_key(Suggestion::unit);
        Ok(found)
    }
}
