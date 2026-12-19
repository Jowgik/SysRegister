//! Where a trigger's id and custom key stand (founder-rulings.md#transaction, answer 4; #trigger-and-action, "B is ok."). The
//! ids of an act's node and actions are issued by the act itself from its trigger (`action::act`), never by the engine's caller.

use trigger::Proven;
use trigger::claim::Custom;
use record::start::Under;
use base::mark::Read;
use crate::command::{Command, Content};
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Work};
use store::action::node::Column as ActNodeColumn;
use store::action::Column as ActionColumn;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use store::node::VersionColumn as NodeVersionColumn;
use record::version;
use store::record::state::VersionColumn;
use sea_query::{Expr, ExprTrait, Query};
use crate::cause::Cause;
use store::transaction::Column as TransactionColumn;
use trigger::refusal::Refusal as TriggerRefusal;
use base::id::Uuid;
use std::collections::BTreeMap;
use store::stored::{Cell, Stored};
use store::wall;
use record::state::VersionRow;
use transaction::Header;

// The acts the engine looks up are read back: every row and atom here is read (`base::mark::Read`).

/// The version of each generic unit kind: they are shipped in the crates and change only by an engine release (design.md section 4),
/// and the first release is the first version. Open with the founder: docs/runs/2026-11-19/lanes/act-units-kind/open.md, point 1.
const GENERIC_VERSION: i64 = 1;

impl Command {
    /// What the trigger of an act is realized under: the trigger kind the command names for it (a typed field of the command,
    /// covered by the hash its origin signs); for a caused trigger, the kind that caused it, at the version it names; and, when a
    /// command names none, the generic Trigger kind of the atom (design.md section 4, "Generic unit kinds"; founder, 2026-11-19:
    /// "yes. one trigger kind").
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name, which a text column holds.
    pub(crate) fn trigger_kind(&self) -> Result<Under, record::refusal::Refusal> {
        match self.started() {
            crate::command::Started::ByKind(initiated) => Under::of(initiated.caused().kind(), initiated.caused().version()),
            crate::command::Started::ByOrigin => match self.trigger_kind_named() {
                crate::command::Realized::Kind(under) => Ok(under.clone()),
                crate::command::Realized::Generic => Under::of(unit::records::Generic::Trigger.name(), GENERIC_VERSION),
            },
        }
    }
}

impl Content {
    /// What the transaction of an act is realized under: the generic Transaction kind (design.md section 4). No command names
    /// another transaction kind, so every transaction is under this one (open.md, point 2).
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name, which a text column holds.
    pub(crate) fn transaction_kind(&self) -> Result<Under, record::refusal::Refusal> {
        match self.transaction_kind_named() {
            crate::command::Realized::Kind(under) => Ok(under.clone()),
            crate::command::Realized::Generic => Under::of(unit::records::Generic::Transaction.name(), GENERIC_VERSION),
        }
    }

    /// What the action of an act is realized under: the operation kind the command calls, at the version it calls (the version the
    /// act is judged under, design.md 4.7, which the judge holds to the kind in force: `kind_rules::judge`), or, when it calls none
    /// and its content is a unit primitive (design.md 4.1: "Unit operations are the primitives"), the generic Operation kind
    /// (open.md, point 1).
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name, which a text column holds.
    pub(crate) fn operation_kind(&self) -> Result<Under, record::refusal::Refusal> {
        match self.calling_kind() {
            crate::command::Realized::Kind((name, version)) => Under::of(name, version),
            crate::command::Realized::Generic => Under::of(unit::records::Generic::Operation.name(), GENERIC_VERSION),
        }
    }
}

/// Where a trigger stands (founder-rulings.md#transaction, 2026-11-11, answer 4; #trigger-and-action, "B is ok.").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The ask may be run: its trigger id and its key are unused, or it moves no value and carries no key.
    Free,
    /// The same ask came before under this trigger id or this key: its recorded outcome, to be returned with nothing written.
    Repeat(Outcome),
    /// The ask is refused as a whole, and the refusal is recorded: a value-moving ask with no key, or a key used by another
    /// ask (a key stays used after a refusal, too).
    Refuse(Cause),
    /// The ask is refused and nothing is written: its trigger id already names an act or a repeat of another ask, and a
    /// trigger is written once, so this refusal has no trigger of its own to be recorded under.
    Unrecorded(TriggerRefusal),
}

/// What a trigger asked: the hash of its command, its agent and its action. Two triggers ask the same when all three are the
/// same (as `trigger::Trigger::asks_as` holds it); the origin and the custom key are what an ask is found by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Asked {
    payload: [u8; 32],
    agent: Uuid,
    action: Uuid,
}

impl Asked {
    /// The ask of a hash, an agent and an action.
    #[must_use]
    pub const fn new(payload: [u8; 32], agent: Uuid, action: Uuid) -> Self {
        Self { payload, agent, action }
    }

    /// The ask of a proven trigger.
    #[must_use]
    pub const fn of(trigger: &Proven) -> Self {
        Self::new(trigger.payload(), trigger.agent(), trigger.action())
    }
}

/// What a used trigger id answers a retry of its ask with, as the writer holds it (docs/design.md, section 8: "Decisions read
/// memory, never the database."; founder-rulings.md#trigger-and-action, "B is ok.": "a retry of the same command returns its
/// recorded outcome").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    /// The outcome its act or its repeat row recorded: kept from the writer's own result, or loaded from the rows the audit
    /// vouches for.
    Answered(Outcome),
    /// The trigger is on record, but the rows its outcome is read from are not among those the audit vouches for (a failing
    /// tag or seal, design.md section 11): a retry is answered with `ActWithoutAction` and nothing is written.
    Unvouched,
}

impl Recorded {
    /// The outcome a retry of the ask is answered with.
    ///
    /// # Errors
    /// `ActWithoutAction` when the audit vouches for no outcome of the trigger.
    fn answer(&self) -> Result<Outcome, Refusal> {
        match self {
            Self::Answered(outcome) => Ok(outcome.clone()),
            Self::Unvouched => Err(Refusal::ActWithoutAction),
        }
    }
}

/// Every trigger id and custom key the wall has used, as the writer holds them (docs/design.md, section 8: "Decisions read
/// memory, never the database."): each trigger id with what it asked and the outcome it recorded, and each origin's custom
/// key with the trigger ids that came under it. Loaded with the writer's memory from the rows whose tags hold and kept by the
/// writer's own writes, so a row changed around the engine frees neither a key nor a trigger id, and changes no answer to a
/// retry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Used {
    triggers: BTreeMap<Uuid, (Asked, Recorded)>,
    /// Each origin's custom key with the asks that came under it, each ask with the first trigger id that asked it.
    keys: BTreeMap<(Uuid, String), BTreeMap<Asked, Uuid>>,
}

impl Used {
    /// No trigger id and no key used yet.
    #[must_use]
    pub const fn none() -> Self {
        Self { triggers: BTreeMap::new(), keys: BTreeMap::new() }
    }

    /// The trigger `id`, of `origin`, under the custom key `custom`, asking `asked`, is recorded as `recorded`.
    pub fn spend(&mut self, id: Uuid, origin: Uuid, custom: &Custom, asked: Asked, recorded: Recorded) {
        let _first = self.triggers.insert(id, (asked.clone(), recorded));
        match custom {
            Custom::Absent => {}
            Custom::Key(key) => {
                let _first = self.keys.entry((origin, key.clone())).or_default().entry(asked).or_insert(id);
            }
        }
    }


    /// Where the trigger stands for this command, decided from what the writer holds of the wall's trigger ids and keys, the
    /// recorded outcome of a repeated ask included: no row is read. A trigger id names one act or one repeat
    /// (founder-rulings.md#trigger-and-action, "B is ok.": "a retry of the same command returns its recorded outcome, a
    /// different command under the same trigger is refused"): the same ask under a used id is answered with its record, another
    /// ask is refused with nothing written. Then the custom key (answer 4): the same key with the same ask returns what was
    /// recorded; a value-moving ask with no key, or a key with another ask, is a recorded refusal.
    ///
    /// # Errors
    /// `ActWithoutAction` when the same ask repeats a trigger whose outcome the audit does not vouch for.
    pub(crate) fn standing(&self, trigger: &Proven, command: &Command) -> Result<Standing, Refusal> {
        let asked = Asked::of(trigger);
        if let Some((held, recorded)) = self.triggers.get(&trigger.id()) {
            return if *held == asked { Ok(Standing::Repeat(recorded.answer()?)) } else { Ok(Standing::Unrecorded(TriggerRefusal::TriggerUsedForAnotherAsk)) };
        }
        match trigger.custom() {
            Custom::Absent if command.moves_value() => Ok(Standing::Refuse(Cause::Trigger(TriggerRefusal::ValueAskWithoutCustomKey))),
            Custom::Absent => Ok(Standing::Free),
            Custom::Key(key) => match self.keys.get(&(trigger.origin(), key.clone())) {
                None => Ok(Standing::Free),
                Some(asks) => match asks.get(&asked).and_then(|id| self.triggers.get(id)) {
                    Some((_held, recorded)) => Ok(Standing::Repeat(recorded.answer()?)),
                    None => Ok(Standing::Refuse(Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk))),
                },
            },
        }
    }
}

/// The lookups of the rows an act node's members are derived from (`act_members`), each a select built by sea-query in its own
/// call (a sea-query expression is not `Send`, so none is held across a database wait), held to the wall by `Wall::holds`.
impl Work {
    /// The header of one transaction.
    fn header_of(wall: Uuid, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(Header::<crate::cause::Cause, Read>::columns())
                .from(TransactionColumn::Table)
                .and_where(wall::holds(wall, TransactionColumn::Wall))
                .and_where(Expr::col(TransactionColumn::Id).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }

    /// The versions one transaction made.
    fn node_versions_of(wall: Uuid, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(node::VersionRow::<Read>::columns())
                .from(NodeVersionColumn::Table)
                .and_where(wall::holds(wall, NodeVersionColumn::Wall))
                .and_where(Expr::col(NodeVersionColumn::Tx).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }

    fn versions_of(wall: Uuid, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(VersionRow::<Read>::columns())
                .from(VersionColumn::Table)
                .and_where(wall::holds(wall, VersionColumn::Wall))
                .and_where(Expr::col(VersionColumn::Tx).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }
}

/// The members of an act's node, derived from the rows of the act and never read from membership rows (docs/design.md,
/// section 3: "Members derived from the transaction's changes"): its trigger, its action, its transaction and each unit its
/// transaction made a version of, each read by a key (the node, the transaction).
impl Work {
    fn act_node_of(wall: Uuid, node: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(action::node::Row::<crate::cause::Cause, Read>::columns())
                .from(ActNodeColumn::Table)
                .and_where(wall::holds(wall, ActNodeColumn::Wall))
                .and_where(Expr::col(ActNodeColumn::Node).eq(Expr::val(Cell::Id(node).value())))
                .to_owned(),
        )
    }

    /// The members of the act node `node`, in a fixed order: trigger, action, transaction, then the units in version order.
    ///
    /// # Errors
    /// The database's refusal; `NodeUnknown` when `node` is no act node of the wall.
    pub(crate) async fn act_members(&mut self, node: Uuid) -> Result<Vec<Member>, Refusal> {
        let wall = self.wall();
        let acts: Vec<action::node::Row<crate::cause::Cause, Read>> = self.select(Self::act_node_of(wall, node)?).await?;
        let act = acts.into_iter().next().ok_or(NodeRefusal::NodeUnknown)?;
        let headers: Vec<Header<crate::cause::Cause, Read>> = self.select(Self::header_of(wall, act.transaction())?).await?;
        let header = headers.into_iter().next().ok_or(NodeRefusal::NodeUnknown)?;
        let actions: Vec<action::Row<Read>> = self.select(Self::action_at(wall, node)?).await?;
        let mut versions: Vec<VersionRow<Read>> = self.select(Self::versions_of(wall, header.id())?).await?;
        VersionRow::<Read>::in_sealed_order(&mut versions);
        let mut members = vec![Member::Trigger(header.trigger())];
        members.extend(actions.iter().map(|action| Member::Action(action.id())));
        members.push(Member::Transaction(header.id()));
        members.extend(versions.iter().map(|row| Member::Record(row.unit())));
        // A node whose facts the act changed (a later version under its transaction) is a member, as the act made it
        // (`Act::begin_linking`); the nodes the act began (their first version) are not.
        let mut changed: Vec<node::VersionRow<Read>> = self.select(Self::node_versions_of(wall, header.id())?).await?;
        changed.retain(|row| row.version() != version::FIRST);
        changed.sort_by_key(node::VersionRow::<Read>::node);
        members.extend(changed.iter().map(|row| Member::Node(row.node())));
        Ok(members)
    }

    fn action_at(wall: Uuid, node: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(<::action::Row as store::stored::Stored>::columns())
                .from(ActionColumn::Table)
                .and_where(wall::holds(wall, ActionColumn::Wall))
                .and_where(Expr::col(ActionColumn::Node).eq(Expr::val(Cell::Id(node).value())))
                .to_owned(),
        )
    }
}
