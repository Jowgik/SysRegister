//! The beginning of a node.

use crate::fact::{Checked, Statement};
use crate::header::Header;
use crate::last::Last;
use crate::node_unit::Node;
use crate::refusal::Refusal;
use crate::state::State;
use base::id;
use base::id::Uuid;
use base::leaf::Field;
use record::start::Under;
use std::marker::PhantomData;
use trigger::Trigger;

/// The tag of the seed an act's node's id is issued from.
const ACT_TAG: &str = "act.node";

/// The kind of an act node (design.md section 3, "Act node"): every node has a kind, and an act node is made only by `Node::of_act`,
/// so its kind is the node sort's own, held here once and never chosen by a caller.
const ACT_KIND: &str = "act";

/// The version of the act node kind.
const ACT_KIND_VERSION: i64 = 1;

impl<F: Checked> Node<F> {
    /// The node of the act `trigger` was written by: its id issued here from the trigger as the writer proved and wrote it,
    /// never by a caller, its wall and transaction the trigger's, its first version at `time`, the time of that transaction's
    /// header, which the act holds, asserting `facts`, each the checked fact the engine's declaration check made. The id is a
    /// function of the trigger, whose leaf holds the time the writer gave it, so it is a function of the commit
    /// (founder-rulings.md#transaction, rule 6); its time field is that time, its bits `id::derive`'s.
    ///
    /// # Errors
    /// The abstract unit's refusal of the leaf or the id; as `State::following` for a first version.
    pub fn of_act(trigger: &Trigger, time: i64, facts: Vec<F>) -> Result<Self, Refusal> {
        let id = id::derived(ACT_TAG, &[Field::Leaf(trigger.leaf())], trigger.time())?;
        let header = Header { wall: trigger.wall(), id, under: Under::of(ACT_KIND, ACT_KIND_VERSION)?, mark: PhantomData };
        Self::start(header, trigger.transaction(), time, facts)
    }

    /// The new node whose row is `header`, begun by the transaction `tx` at its time `time` (the id and time of the transaction's
    /// own header, which the act holds), asserting its facts, each the checked fact the engine's declaration check made. Private:
    /// an act begins its node by `of_act`, a request its nodes by `Asked::admit`.
    ///
    /// # Errors
    /// As `State::following` for a first version.
    pub(crate) fn start(header: Header, tx: Uuid, time: i64, facts: Vec<F>) -> Result<Self, Refusal> {
        let state = State::following(&header, &Last::Never, header.wall, tx, time, facts.into_iter().map(Statement::assert).collect())?;
        Ok(Self { header, state })
    }
}
