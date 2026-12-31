//! States what a plan asks of the writer's memory.

use crate::kind_rules::act_plan::asserted_by::AssertedBy;
use crate::kind_rules::act_plan::blocks::Blocks;
use crate::kind_rules::act_plan::declarer::Declarer;
use crate::kind_rules::act_plan::in_measure::InMeasure;
use crate::kind_rules::act_plan::indexed::Indexed;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::act_plan::unopened::Unopened;
use crate::cause::Cause;
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::refusal::Rule;
use base::fact::Fact;
use base::id::Uuid;
use operators::rule::Headcount;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::{Comparison, UniqueKey};

/// What the writer holds that the plan reads, in its turn: the current facts of units and the nodes of each membership kind.
/// The writer's `Memory` is one; a test is another.
pub trait Standing {
    /// What a unit's or a node's current row of `attribute` states.
    fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated;

    /// Every fact a unit or a node currently holds: its last assertion of each attribute it asserts.
    fn facts_of(&self, unit: Uuid) -> Vec<Fact>;

    /// Every fact a unit or a node currently holds, each sensitive value opened: what a rule that reads the unit's facts is judged
    /// with. A standing that holds no sealed value gives `facts_of`; the writer's gives each sealed value opened, or why one was not
    /// (`Unopened`), so a value that cannot be opened refuses the act and is never left out.
    ///
    /// # Errors
    /// `Unopened` for the first sealed value the standing cannot open.
    fn opened_facts_of(&self, unit: Uuid) -> Result<Vec<Fact>, Unopened> {
        Ok(self.facts_of(unit))
    }

    /// What a unit or a node is realized under: the kind property its start row or its node row holds.
    fn pin_of(&self, unit: Uuid) -> Pinning;

    /// The nodes the kind named `kind` pins, each with its current members.
    fn nodes_pinned(&self, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>>;

    /// The current members of `node`, a node the kind named `kind` pins: what `nodes_pinned` holds of it. The writer's memory
    /// answers by the node's key in its roster (design.md section 3: "Current members and count are keyed reads"), so an act reads
    /// the members of the nodes it touches and never every node of their kind.
    fn members_of(&self, node: Uuid, kind: &str) -> BTreeSet<Uuid> {
        self.nodes_pinned(kind).remove(&node).into_iter().flatten().collect()
    }

    /// The units the kind named `kind` pins: each one whose current pin names it.
    fn units_pinned(&self, kind: &str) -> Vec<Uuid>;

    /// The attributes whose declarations stand and require their fact at a start and after (`Memory::required_facts`). A standing
    /// that holds no declarations answers none.
    ///
    /// # Errors
    /// The refusal of the declarations read from memory.
    fn required_attributes(&self) -> Result<Vec<Uuid>, Cause> {
        Ok(Vec::new())
    }

    /// The units of the mark `declarer` puts on `attribute`, compared by `comparison`, by the value each states. A standing that holds
    /// no such index says so, and every unit is read (`Indexed::EveryUnit`); the writer's memory holds one.
    fn indexed(&self, _declarer: &Declarer, _attribute: Uuid, _comparison: &Comparison) -> Indexed<'_> {
        Indexed::EveryUnit
    }

    /// The units of the key `key` the declaration `declarer` holds, by the tuple each states. A standing that holds no such index
    /// says so, and every unit is read (`Indexed::EveryUnit`); the writer's memory holds one. A standing holding only a single
    /// fact's index answers a key of one fact through `indexed`, and every longer key reads every unit.
    fn indexed_key(&self, declarer: &Declarer, key: &UniqueKey) -> Indexed<'_> {
        let mut parts = key.parts();
        let Some(first) = parts.next() else { return Indexed::EveryUnit };
        if parts.next().is_some() { return Indexed::EveryUnit; }
        self.indexed(declarer, first.attribute(), first.comparison())
    }

    /// The nodes `unit` is a member of now.
    fn nodes_holding(&self, unit: Uuid) -> BTreeSet<Uuid>;

    /// Whether `node` holds `member` now.
    fn is_member(&self, node: Uuid, member: Uuid) -> bool {
        self.nodes_holding(member).contains(&node)
    }

    /// How many members `node`, a node the kind named `kind` pins, holds of each kind, in each state, those of `without` left out: what
    /// the count rules and the node rules judge (ADR 0020, decision 5). The writer's memory answers from the count it keeps of the
    /// node, by the node's key, when `judged` states the kinds in force, and reads each member for others; a standing that keeps none reads
    /// each member.
    ///
    /// # Errors
    /// The refusal of a member's state that cannot be read (`ActPlan::stands`); `CountOverflows`, as the kinds pass it up.
    fn members_counted(&self, judged: &JudgedUnder<'_>, node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule>
    where
        Self: Sized,
    {
        ActPlan::members_read(self, judged.kinds(), node, kind, without)
    }

    /// How many nodes of the kind named `kind` `member` is in, in each state, those of `without` left out: as `members_counted`.
    ///
    /// # Errors
    /// As `members_counted`.
    fn nodes_counted(&self, judged: &JudgedUnder<'_>, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule>
    where
        Self: Sized,
    {
        ActPlan::nodes_read(self, judged.kinds(), member, kind, without)
    }

    /// The agent of the act that last asserted `attribute` of `unit` before the act being judged: the agent of the trigger of that
    /// act, read through it and never copied onto the fact.
    fn agent_of(&self, unit: Uuid, attribute: Uuid) -> AssertedBy;

    /// What `unit` holds in `measure` before the act being judged.
    fn holding_of(&self, unit: Uuid, measure: Uuid) -> InMeasure;

    /// The blocks that contain `unit`, by id. The seam of "every act checks every block that contains any unit it touches, on every
    /// path" (founder-rulings.md#atoms-and-units, 2026-11-18, "3. c. check speed"): `judge::judge`, given the standing beside the kinds, will ask it of each
    /// unit an act touches and judge the act against each block's rules, a block holding its units' rules by reference. No block is built
    /// yet, so the wall's memory answers `Blocks::NotBuilt`; the block crate answers it, and no other file of this judge changes.
    fn blocks_containing(&self, unit: Uuid) -> Blocks;
}
