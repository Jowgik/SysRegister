//! Holds what the judge reads of an act.

use crate::command::Realized;
use crate::kind_rules::act_plan::acting::Acting;
use crate::kind_rules::act_plan::block::Block;
use crate::kind_rules::act_plan::declarer::Declarer;
use crate::kind_rules::act_plan::entrance::Entrance;
use crate::kind_rules::act_plan::landed::Landed;
use crate::kind_rules::act_plan::moved::Moved;
use crate::kind_rules::act_plan::stating::Stating;
use crate::kind_rules::kinds::{Began, Held};
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};

/// What the judge reads of an act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActPlan {
    /// The kind property of each unit the act touches: a unit pinned to no kind is refused `UnitWithoutKind` when the plan is made.
    pub(super) units: BTreeMap<Uuid, Under>,
    /// The units of each declaration the act touches that holds a unique fact, with the marked facts each holds before the act: what
    /// the judge's uniqueness check reads of the wall's other units. Of a mark the standing holds by value they are the units that
    /// hold a value the act states, of any other mark every unit of the declaration (`ActPlan::peered`). A unit the act touches is
    /// judged by its facts after the act, never by these.
    pub(super) peers: BTreeMap<Declarer, BTreeMap<Uuid, BTreeMap<Uuid, FactValue>>>,
    pub(super) began: BTreeSet<Uuid>,
    /// The facts the start of each unit gave it, for a unit the act both starts and changes: what its kind begins it by, since its facts
    /// after the act (`facts`) are those the change left.
    pub(super) begun: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>>,
    pub(super) steps: Vec<Moved>,
    pub(super) legs: Vec<Landed>,
    pub(super) blocks: Vec<Block>,
    /// The facts each unit the act starts or changes states after the act, with the attributes the act itself states of it.
    pub(super) facts: BTreeMap<Uuid, Stating>,
    /// How the act enters: by a primitive, by the founding, or by calling an operation kind.
    pub(super) entrance: Entrance,
    /// The operation kinds the act's call reaches below the one it names.
    pub(super) below: Vec<Under>,
    /// The attributes of the facts the act's action states, the engine's carried-version facts not among them.
    pub(super) action_stated: Vec<Uuid>,
    /// The attributes of the facts the act's transaction states.
    pub(super) transaction_stated: Vec<Uuid>,
    /// The transaction kind the act names, or the generic Transaction kind.
    pub(super) transaction_under: Realized<Under>,
    /// The attributes of the facts the act's trigger states.
    pub(super) trigger_stated: Vec<Uuid>,
    /// The trigger kind in force the trigger is realized under, or the generic Trigger kind.
    pub(super) trigger_kind: Realized<Held>,
    /// The act's reason and effects, as a transaction kind reads them.
    pub(super) acting: Acting,
    /// The act's time.
    pub(super) time: i64,
}

impl ActPlan {
    /// The plan of an act with the reason and effects `acting` names, at `time`, that touches nothing a kind judges yet: each
    /// part it touches is added by its own call. No reason and no time is assumed.
    #[must_use]
    pub fn acted(acting: Acting, time: i64) -> Self {
        Self { units: BTreeMap::new(), peers: BTreeMap::new(), began: BTreeSet::new(), begun: BTreeMap::new(), steps: Vec::new(), legs: Vec::new(), blocks: Vec::new(), facts: BTreeMap::new(), entrance: Entrance::Primitive, below: Vec::new(), action_stated: Vec::new(), transaction_stated: Vec::new(), transaction_under: Realized::Generic, trigger_stated: Vec::new(), trigger_kind: Realized::Generic, acting, time }
    }

    /// The attributes the act's trigger states.
    #[must_use]
    pub fn trigger_stated(&self) -> &[Uuid] {
        &self.trigger_stated
    }

    /// The trigger kind in force the act's trigger is realized under, or the generic Trigger kind.
    #[must_use]
    pub const fn trigger_kind(&self) -> Realized<&Held> {
        self.trigger_kind.as_ref()
    }

    /// The attributes the act's action states.
    #[must_use]
    pub fn action_stated(&self) -> &[Uuid] {
        &self.action_stated
    }

    /// The attributes the act's transaction states.
    #[must_use]
    pub fn transaction_stated(&self) -> &[Uuid] {
        &self.transaction_stated
    }

    /// The transaction kind the act names, or the generic Transaction kind.
    #[must_use]
    pub const fn transaction_under(&self) -> Realized<&Under> {
        self.transaction_under.as_ref()
    }

    /// Whether the act starts `unit`, changes it, or starts it and then changes it.
    #[must_use]
    pub fn began_of(&self, unit: Uuid) -> Began {
        match (self.began.contains(&unit), self.begun.get(&unit)) {
            (true, Some(begun)) => Began::StartedThenChanged(begun.clone()),
            (true, None) => Began::Started,
            (false, Some(_) | None) => Began::Changed,
        }
    }

    /// The pin of each unit the act touches, in the order of the units' ids.
    pub fn units(&self) -> impl Iterator<Item = (Uuid, &Under)> {
        self.units.iter().map(|(unit, pin)| (*unit, pin))
    }

    /// The pin of `unit`, read by its key: none when the act does not touch it.
    #[must_use]
    pub fn pin_of(&self, unit: Uuid) -> Option<&Under> {
        self.units.get(&unit)
    }

    /// The state steps, in the order taken.
    #[must_use]
    pub fn steps(&self) -> &[Moved] {
        &self.steps
    }

    /// The legs, in the order of the act's paths.
    #[must_use]
    pub fn legs(&self) -> &[Landed] {
        &self.legs
    }

    /// The nodes of each membership kind after the act.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// The units of the declaration `declarer` owns other than those the act touches, each with the facts it holds before the act:
    /// the peers the uniqueness check reads. A mark the kind declares reads the kind's unmodded units; a mark a unit's mod declares
    /// reads the units under that same version of the kind. `ActPlan::of` fills it when a declarer the act touches holds a unique
    /// fact; a hand-built plan fills it with `holding`.
    pub fn peers(&self, declarer: &Declarer) -> impl Iterator<Item = (&Uuid, &BTreeMap<Uuid, FactValue>)> + '_ {
        self.peers.get(declarer).into_iter().flat_map(|units| units.iter())
    }

    /// How the act enters: by a primitive, by the founding, or by calling an operation kind.
    #[must_use]
    pub const fn entrance(&self) -> &Entrance {
        &self.entrance
    }

    /// The operation kinds the act's call reaches below the one it names.
    #[must_use]
    pub fn below(&self) -> &[Under] {
        &self.below
    }

    /// The units the act starts or changes, a path's two units among them, each with the facts it states after the act and whether
    /// the act starts it.
    pub fn stated(&self) -> impl Iterator<Item = (Uuid, &BTreeMap<Uuid, FactValue>, Began)> {
        self.facts.iter().map(|(unit, stating)| (*unit, &stating.after, self.began_of(*unit)))
    }

    /// The act's reason and effects.
    #[must_use]
    pub const fn acting(&self) -> &Acting {
        &self.acting
    }

    /// The act's time.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }
}
