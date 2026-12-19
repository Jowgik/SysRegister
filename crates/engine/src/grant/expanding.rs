//! What is named of a call, expanded into a content.

use crate::command::changing::Changing;
use crate::command::content::Content;
use crate::command::fact_ask::FactAsk;
use crate::command::starting::Starting;
use crate::grant::naming::Naming;
use crate::kind_rules::kinds::{Held as KindHeld, HeldKind, HeldState, WallKinds};
use crate::kind_rules::refusal::Rule as KindRule;
use base::fact::FactValue;
use base::id::Uuid;
use node::fact::Ask;
use node::link::Beginning;
use node::member::Member as Joined;
use record::fact::Stance;
use record::path::Move;
use std::collections::BTreeMap;
use unit::operations::{NodeName, Part, Place};

/// The tag of the seed the id of a unit a call starts is derived from.
const UNIT_TAG: &str = "call.unit";

impl Naming {
    /// The change set of the call: the units it starts, the nodes it begins and the paths it moves, made from the arguments and the held
    /// kind's steps alone (docs/design.md 4.2: "the change set is the operation's own expansion"). Each step's parts are the kind's own
    /// (`Kind::call`); the kind a unit or a node is made under is the version in force on the wall, its sides and its first state its
    /// kind's. The id of each unit is derived from the wall, the transaction `tx` and its position among the units the call starts, at
    /// `time`, so the same call at the same time expands to the same change set.
    ///
    /// # Errors
    /// As `resolve`; `UnitOfNoKindInForce` for a unit made under a kind the wall does not hold or one that is no unit kind with a
    /// start, or a node begun under a kind that is no membership kind; `OperationArgumentsWrong` for a name or a position the call does not give; the refusal of the unit below, whole, for a unit name, a fact text, a node or a path it refuses (`KindRule::Unit`, `KindRule::Node`).
    pub(crate) fn expand(&self, content: Content, kinds: &WallKinds, time: i64) -> Result<Content, KindRule> {
        let held = self.held(kinds)?;
        let parts = held.call_with(&self.borrowed(), &self.borrowed_units()).map_err(KindRule::Unit)?;
        let (wall, tx) = (kinds.wall(), content.transaction());
        // Each unit argument keyed by its unit, with the kind of the first parameter that names it: a change of a unit argument whose
        // parameter declares a membership kind names that node (`Changing::aimed`).
        let mut handed: BTreeMap<Uuid, &str> = BTreeMap::new();
        for (unit, kind) in self.handed_kinds(kinds)? {
            let _first = handed.entry(unit).or_insert(kind);
        }
        let mut content = content;
        // The nodes the call begins, in order: a node's position is how many were begun before it.
        let mut nodes: Vec<Uuid> = Vec::new();
        let mut named: BTreeMap<String, Uuid> = BTreeMap::new();
        let mut begun: BTreeMap<String, Uuid> = BTreeMap::new();
        // The leaves follow every node the call begins, as the links of a content are asked.
        let mut leaves: Vec<(Joined, Uuid)> = Vec::new();
        for part in parts {
            match part {
                Part::Start { unit, kind, facts } => {
                    let made = kinds.in_force(&kind).ok_or(KindRule::UnitOfNoKindInForce)?;
                    let (state, first) = made.start()?;
                    let id = Self::unit_id(wall, tx, content.starts().len(), time)?;
                    let mut starting = Starting::restored(id, made.start_sides()?, made.under()?, state).stating(FactAsk::new(state, FactValue::text(first).map_err(KindRule::from)?, Stance::Assert));
                    for (attribute, value) in facts {
                        starting = starting.stating(FactAsk::new(attribute, value, Stance::Assert));
                    }
                    let _first = named.insert(unit, id);
                    content = content.starting(starting);
                }
                Part::Join { node, kind, members, facts } => {
                    let made = kinds.in_force(&kind).ok_or(KindRule::UnitOfNoKindInForce)?;
                    if !matches!(made, KindHeld::Membership(_)) {
                        return Err(KindRule::UnitOfNoKindInForce);
                    }
                    let under = made.under()?;
                    let mut joined = Vec::with_capacity(members.len());
                    for member in &members {
                        joined.push(Joined::Record(Self::unit_of(member, &named)?));
                    }
                    let (first, others) = joined.split_first().ok_or(KindRule::OperationArgumentsWrong)?;
                    let asked = facts.into_iter().map(|(attribute, value)| Ask::Fact { attribute, value }).collect();
                    let begins = Beginning::restored(wall, tx, nodes.len(), first.clone(), others, asked, under).map_err(KindRule::from)?;
                    if let NodeName::Named(name) = node {
                        let _first = begun.insert(name, begins.id());
                    }
                    nodes.push(begins.id());
                    content = content.beginning(begins);
                }
                Part::Path { measure, minor, from, to } => {
                    let moved = Move::declared(measure, minor, Self::unit_of(&from, &named)?, Self::unit_of(&to, &named)?).map_err(KindRule::from)?;
                    content = content.moving(moved);
                }
                Part::State { unit, facts } => content = content.changing(Self::changing(unit, facts, Stance::Assert).aimed(&handed, kinds)?),
                Part::Retract { unit, facts } => content = content.changing(Self::changing(unit, facts, Stance::Retract).aimed(&handed, kinds)?),
                Part::Leave { unit, node } => {
                    let left = begun.get(&node).ok_or(KindRule::OperationArgumentsWrong)?;
                    leaves.push((Joined::Record(unit), *left));
                }
            }
        }
        for (member, node) in leaves {
            content = content.stepping(member, node, node::change::Step::Leave);
        }
        Ok(content)
    }

    /// The id of the unit a part names: the existing unit a unit parameter's argument names, or the unit an earlier part started.
    fn unit_of(place: &Place, named: &BTreeMap<String, Uuid>) -> Result<Uuid, KindRule> {
        match place {
            Place::Held(unit) => Ok(*unit),
            Place::Made(name) => named.get(name).copied().ok_or(KindRule::OperationArgumentsWrong),
        }
    }

    /// The change of the existing unit `unit` that states, or takes back, each fact.
    fn changing(unit: Uuid, facts: Vec<(Uuid, FactValue)>, stance: Stance) -> Changing {
        facts.into_iter().fold(Changing::new(unit), |change, (attribute, value)| change.stating(FactAsk::new(attribute, value, stance.clone())))
    }

    /// The id of the unit the call starts at `position`: a version 7 id whose time field is `time` and whose other bits are the leaf of
    /// the wall, the transaction and the position (`id::derive`), never an id a caller gave.
    fn unit_id(wall: Uuid, tx: Uuid, position: usize, time: i64) -> Result<Uuid, KindRule> {
        use base::leaf::Field;
        let unreadable = KindRule::from;
        base::id::derived(UNIT_TAG, &[Field::Id(wall), Field::Id(tx), Field::count(position).map_err(unreadable)?], time).map_err(unreadable)
    }
}
