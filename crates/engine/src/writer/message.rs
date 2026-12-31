//! What a wall's writer is sent.

use super::time::Arrival;
use crate::command::{Command, Sent};
use crate::kind_rules::carried::Carried;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::sealing::held::HeldUnit;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;
use tokio::sync::oneshot;
use trigger::key::PublicKey;

/// What a wall's writer is sent: a command and where its answer goes, or the order to stop.
#[derive(Debug)]
pub enum Envelope {
    /// A command to apply, and where its answer goes.
    Command {
        /// The command: one act, whole or written and not yet parsed.
        command: Box<Sent>,
        /// What its caller's task made ready: the check of its trigger's signature and the ask for the time.
        arrival: Box<Arrival>,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Outcome, Refusal>>,
    },
    /// An order taken between batches, after every command that arrived before it (`Control`).
    Control(Control),
    /// Stop taking commands and give the account of the run.
    Stop,
}

/// A command in a batch and where its answer goes.
#[derive(Debug)]
pub struct Pending {
    /// The command: one act, whole or written and not yet parsed.
    pub(super) command: Sent,
    /// What its caller's task made ready for the decider (`Writer::submit`).
    pub(super) arrival: Arrival,
    /// Where the answer goes.
    pub(super) answer: oneshot::Sender<Result<Outcome, Refusal>>,
}

/// What the writer takes between batches, after every command that arrived before it: each case is one order, with where its
/// answer goes.
#[derive(Debug)]
pub enum Control {
    /// The wall's founding.
    Founding {
        /// The first key.
        first: Box<PublicKey>,
        /// The founding act.
        founding: Box<Command>,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Outcome, Refusal>>,
    },
    /// Commands to apply as one batch of their own.
    Together {
        /// The commands, each with where its answer goes.
        commands: Vec<Pending>,
    },
    /// The units held out, asked for.
    Held {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Vec<HeldUnit>, Refusal>>,
    },
    /// The nodes whose stored members form a nesting loop, asked for.
    Looped {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Vec<Uuid>, Refusal>>,
    },
    /// The read scope of a reader over the units it lists or reads, asked for.
    ReadScope {
        /// The agent of the wall that reads.
        agent: Uuid,
        /// The units the read asks: the one unit of a single read, or every unit a list would list.
        units: Vec<Uuid>,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<crate::grant::ReadScope, Refusal>>,
    },
    /// How many units of each kind a reader's read grant reaches, asked for.
    UnitCounts {
        /// The agent of the wall that reads.
        agent: Uuid,
        /// Where the answer goes: by the kind's name, how many of its units the reader reaches.
        answer: oneshot::Sender<Result<BTreeMap<String, usize>, Refusal>>,
    },
    /// Whether an agent holds a grant of the wall, asked for.
    Granted {
        /// The agent.
        agent: Uuid,
        /// Where the answer goes: nothing for an agent that holds one, the refusal for one that holds none.
        answer: oneshot::Sender<Result<(), Refusal>>,
    },
    /// The kinds the wall holds in force, asked for.
    Kinds {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<crate::kind_rules::kinds::WallKinds, Refusal>>,
    },
    /// The unit of a kind holding a value of a fact its kind declares unique, asked for.
    UniqueUnit {
        /// The kind's name.
        kind: String,
        /// The attribute the kind marks unique.
        attribute: Uuid,
        /// The value the unit holds.
        value: FactValue,
        /// Where the answer goes: the unit that holds the value, or none.
        answer: oneshot::Sender<Result<Option<Uuid>, Refusal>>,
    },
    /// The wall read again and audited.
    Restore {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Vec<HeldUnit>, Refusal>>,
    },
    /// The attempts timer's minute, struck by hand.
    #[cfg(feature = "hand-clock")]
    Minute {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<(), Refusal>>,
    },
    /// The units that block a move, asked for.
    Blocking {
        /// The move.
        carried: Box<Carried>,
        /// The act that makes the move.
        tx: Uuid,
        /// The move's time.
        time: i64,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Vec<Uuid>, Refusal>>,
    },
    /// The wall's clock looked at for due times.
    Due {
        /// Where the answer goes.
        answer: oneshot::Sender<Result<Vec<Outcome>, Refusal>>,
    },
    /// Destroy the key of a personal value: erasure (design.md section 10). It writes nothing to the record, so its history
    /// stays whole; the key service records the value and the value no longer opens.
    Erase {
        /// The agent the erasure is by.
        agent: Uuid,
        /// The unit and the facts whose values' keys are destroyed.
        erasure: crate::keys::Erasure,
        /// Where the answer goes: how many of the values' rows had their keys destroyed.
        answer: oneshot::Sender<Result<u64, Refusal>>,
    },
    /// Destroy again, from the record, the keys an erasure act destroys (ADR 0012, Atomicity).
    EraseAgain {
        /// The erasure act.
        transaction: Uuid,
        /// Where the answer goes: how many of the values' rows had their keys destroyed.
        answer: oneshot::Sender<Result<u64, Refusal>>,
    },
    /// Open the sensitive values of a unit's fact rows for the service role.
    Reveal {
        /// The role the read was proven for.
        role: crate::opening::ServiceRole,
        /// The unit the rows are of.
        unit: Uuid,
        /// The rows, as stored.
        rows: Vec<crate::opening::SealedRow>,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<crate::opening::Revealed, Refusal>>,
    },
    /// One typed effect or outbox act, applied by the writer's one path.
    Effect {
        /// The act.
        act: crate::effect::EffectAct,
        /// Where the answer goes.
        answer: oneshot::Sender<Result<crate::effect::EffectAnswer, Refusal>>,
    },
}
