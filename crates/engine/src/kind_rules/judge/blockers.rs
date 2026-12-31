//! Finds every unit or node of the wall that breaks a version of a kind.

use crate::kind_rules::act_plan::{ActPlan, DataStep, Standing};
use crate::kind_rules::judge::judging::Judging;
use crate::kind_rules::kinds::{Held, HeldKind, JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Suggestion};
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};
use unit::membership::Direction;

impl JudgedUnder<'_> {
    /// The units and the nodes of the wall that break the version `held` of the kind named `name`: each unit in a state the version
    /// does not name, and each node of a membership kind whose members the version's design does not admit as they stand, in the order
    /// of their ids, judged at `time`, the move's own. A rule the version declares judges only the units `step`, the move's data step,
    /// brings (`held_breaks`). A unit of another kind never breaks it.
    ///
    /// # Errors
    /// The refusal that stops a unit's or a node's state being read (`Held::unnamed`, `ActPlan::node_now`), carried whole: a unit or a
    /// node whose state cannot be read is never counted as one that blocks.
    pub(super) fn blockers(&self, held: &Held, name: &str, step: &DataStep, standing: &impl Standing, time: i64) -> Result<Vec<Suggestion>, Rule> {
        let kinds = self.kinds();
        let mut found: Vec<Suggestion> = match held {
            Held::Entity(_) | Held::Agent(_) => {
                let mut stuck = Vec::new();
                for broken in held.unnamed(name, standing)? {
                    let left = kinds.in_force(name).ok_or(Rule::UnitOfNoKindInForce)?;
                    stuck.push(Suggestion::of(broken.unit, Breaks::state_of(left, held, broken.attribute, &broken.state)));
                }
                // A unit also breaks the version moved to when a balance it holds is in a measure the version drops or on a side the
                // version refuses, when it states a fact the version no longer describes, or, brought by the move's data step, when it
                // breaks a rule the version declares (design.md 4.7: "a move, or a new version, is refused while any unit or node breaks
                // it"; "A new version's rule does not judge the units made under the version before it"). Its state and unique facts are
                // read apart, so this reads only what those do not.
                for unit in standing.units_pinned(name) {
                    if let Some(breaks) = kinds.held_breaks(held, unit, step, standing, time)? {
                        stuck.push(Suggestion::of(unit, breaks));
                    }
                }
                // A version that declares a unique fact, or changes its comparison, breaks every unit of the kind that holds a
                // value another holds under the version moved to (design.md 4.7: "refused while any unit ... breaks it").
                stuck.extend(WallKinds::unique_breaks(held, name, standing)?);
                stuck.sort_by_key(Suggestion::unit);
                stuck.dedup_by(|one, other| one.unit() == other.unit());
                stuck
            }
            Held::Membership(kind) => {
                let pin = Under::of(name, held.version())?;
                let nodes = standing.nodes_pinned(name);
                let mut broken: Vec<(Uuid, unit::refusal::Refusal)> = Vec::new();
                for (node, members) in &nodes {
                    match kind.body().direction() {
                        // A node of a flat kind, alone, is judged by the count of its members (ADR 0020, decision 5): the one kept, for the
                        // kinds in force.
                        Direction::Flat => {
                            let state = ActPlan::state_now(standing, *node, kind.body().state())?;
                            let heads = standing.members_counted(self, *node, name, &BTreeSet::new())?;
                            if let Err(refusal) = kind.body().settles_alone(&state, &heads) {
                                broken.push((*node, refusal));
                            }
                        }
                        Direction::Nested(_) => broken.extend(held.broken_by(&pin, BTreeMap::from([(*node, ActPlan::node_now(standing, kinds, kind.body(), *node, members)?)]), time)?),
                    }
                }
                // Each node alone breaks the version, or none does and the nodes together do (a member's count of nodes, or a pair or a
                // member set held twice), which only a kind that bounds a member's nodes or compares member sets can find.
                let together = broken.is_empty() && (kind.body().bounds_members() || kind.body().compares_sets());
                let named: BTreeSet<Uuid> = broken.iter().map(|(node, _refusal)| *node).collect();
                // The nodes read whole, member by member: those the refusal names or is judged among, never one that stands alone.
                let mut read: BTreeMap<Uuid, unit::membership::Node> = BTreeMap::new();
                let mut states: BTreeMap<Uuid, String> = BTreeMap::new();
                for (node, members) in nodes.iter().filter(|(node, _members)| together || named.contains(*node)) {
                    let _first = read.insert(*node, ActPlan::node_now(standing, kinds, kind.body(), *node, members)?);
                    for member in members {
                        let _state = states.insert(*member, ActPlan::state_of_now(standing, kinds, *member)?);
                    }
                }
                if together {
                    broken = held.broken_by(&pin, read.clone(), time)?;
                }
                let mut stuck = Vec::new();
                for (node, refusal) in broken {
                    let left = kinds.in_force(name).ok_or(Rule::UnitOfNoKindInForce)?;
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
