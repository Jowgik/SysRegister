//! Where a trigger's id and custom key stand (founder-rulings.md#transaction, answer 4; #trigger-and-action, "B is ok."). The
//! ids of an act's node and actions are issued by the act itself from its trigger (`action::act`), never by the engine's caller.

use trigger::Proven;
use trigger::claim::{Custom, OperationKey};
use crate::operation::{OperationRecord, OperationState, OperationStep};
use record::start::Under;
use base::mark::Read;
use crate::command::{Command, Content};
use crate::outcome::{Outcome, Refused};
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
use std::collections::btree_map::Entry;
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
    Answered {
        /// The outcome.
        outcome: Outcome,
        /// The transaction the ask's command names: the act's own, or for a repeat, which has no transaction row, the one its stored
        /// command holds. A retry is hashed again under it (`Command::rehashed`).
        transaction: Uuid,
    },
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
            Self::Answered { outcome, transaction: _ } => Ok(outcome.clone()),
            Self::Unvouched => Err(Refusal::ActWithoutAction),
        }
    }

    /// Whether this outcome is the refusal of another ask under an operation key already used (`CustomKeyUsedForAnotherAsk`), recorded in
    /// full or as a repeat, which never decides the key's own state.
    pub(crate) fn secondary(&self) -> bool {
        let another = Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk);
        match self {
            Self::Answered { outcome: Outcome::Refused(done), transaction: _ } => done.cause() == another,
            Self::Answered { outcome: Outcome::Repeated(done), transaction: _ } => done.cause() == another,
            Self::Answered { outcome: Outcome::Applied(_) | Outcome::Unproven(_), transaction: _ } | Self::Unvouched => false,
        }
    }
}

/// Advances the operation record of a new claim by its recorded outcome; an unvouched trigger leaves the claim standing, and an
/// unproven outcome never reaches the record.
///
/// # Errors
/// `OperationStateRefused` for a transition the state model does not allow; `ReplayOfUnproven` for an unproven outcome.
fn settle(record: &mut OperationRecord, recorded: &Recorded, at: i64) -> Result<(), Refusal> {
    match recorded {
        Recorded::Answered { outcome: Outcome::Applied(_), transaction: _ } => record.step(OperationStep::Apply, at)?,
        Recorded::Answered { outcome: Outcome::Refused(_) | Outcome::Repeated(_), transaction: _ } => record.step(OperationStep::Decline, at)?,
        Recorded::Answered { outcome: Outcome::Unproven(_), transaction: _ } => return Err(Refusal::ReplayOfUnproven),
        Recorded::Unvouched => {}
    }
    Ok(())
}

/// Every trigger id and operation key the wall has used, as the writer holds them (docs/design.md, section 8: "Decisions read
/// memory, never the database."): each trigger id with what it asked and the outcome it recorded, and one typed `OperationRecord`
/// for each engine operation key, which owns the key's state and the asks that came under it. Loaded with the writer's memory from
/// the rows whose tags hold and kept by the writer's own writes, so a row changed around the engine frees neither a key nor a
/// trigger id, and changes no answer to a retry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Used {
    triggers: BTreeMap<Uuid, (Asked, Recorded)>,
    /// One record per engine operation key, the one owner of its state (claimed, applied, unknown, reconciled, declined) and its
    /// expiry, with each ask it saw under the key and the first trigger id that asked it.
    operations: BTreeMap<OperationKey, OperationRecord>,
    /// The trigger of each refused act, by the transaction that records the refusal: `triggers` read the other way, kept with it by
    /// `spend`.
    refused: BTreeMap<Uuid, Uuid>,
}

impl Used {
    /// No trigger id and no key used yet.
    #[must_use]
    pub const fn none() -> Self {
        Self { triggers: BTreeMap::new(), operations: BTreeMap::new(), refused: BTreeMap::new() }
    }

    /// The trigger `id`, of `origin`, under the custom key `custom`, asking `asked`, is recorded as `recorded`, at `at`. A keyed
    /// trigger creates or advances the typed operation record under its engine operation identity; a differing ask under a used
    /// key only joins the record's asks and never changes its state.
    ///
    /// # Errors
    /// The custom key's one check; `OperationStateRefused` for a transition the operation model does not allow; `ReplayOfUnproven`
    /// for an unproven outcome.
    pub fn spend(&mut self, id: Uuid, origin: Uuid, custom: &Custom, asked: Asked, recorded: Recorded, at: i64) -> Result<(), Refusal> {
        match &recorded {
            Recorded::Answered { outcome: Outcome::Refused(done), transaction: _ } => {
                let _first = self.refused.insert(done.transaction(), id);
            }
            Recorded::Answered { outcome: Outcome::Applied(_) | Outcome::Repeated(_) | Outcome::Unproven(_), transaction: _ } | Recorded::Unvouched => {}
        }
        match custom {
            Custom::Absent => {}
            Custom::Key(text) => {
                let key = OperationKey::new(origin, text)?;
                match self.operations.entry(key) {
                    Entry::Vacant(slot) => {
                        let held = slot.key().clone();
                        let mut record = OperationRecord::claimed(held, asked.clone(), id, at);
                        settle(&mut record, &recorded, at)?;
                        let _inserted = slot.insert(record);
                    }
                    Entry::Occupied(mut held) => {
                        let record = held.get_mut();
                        let primary = &asked == record.primary();
                        record.asked(asked.clone(), id);
                        if primary {
                            match record.state() {
                                OperationState::Claimed | OperationState::Unknown => settle(record, &recorded, at)?,
                                OperationState::Applied | OperationState::Reconciled | OperationState::Declined => {}
                            }
                        }
                    }
                }
            }
        }
        let _first = self.triggers.insert(id, (asked, recorded));
        Ok(())
    }

    /// The operation record under `key`, when the wall holds one.
    #[must_use]
    pub fn operation_record(&self, key: &OperationKey) -> Option<&OperationRecord> {
        self.operations.get(key)
    }

    /// The state of the operation under `key` at `now`: none when the wall holds no record of it, and a claim past its expiry is
    /// unknown by the engine's owner.
    #[must_use]
    pub fn operation_state(&self, key: &OperationKey, now: i64) -> Option<OperationState> {
        self.operations.get(key).map(|record| record.state_at(now))
    }

    /// The owner's reconciliation of an unknown operation key at `now`: unknown to reconciled; the key is closed and never runs
    /// again, and the documented next act takes a new operation key.
    ///
    /// # Errors
    /// `OperationStateRefused` when no record stands under `key` or the state is not unknown.
    pub fn reconcile(&mut self, key: &OperationKey, now: i64) -> Result<(), Refusal> {
        let record = self.operations.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
        record.reconcile(now)?;
        Ok(())
    }

    /// The owner's decline of an unknown operation key at `now`: unknown to declined; the key stays used and the documented next
    /// act takes a new operation key.
    ///
    /// # Errors
    /// `OperationStateRefused` when no record stands under `key` or the state is not unknown.
    pub fn decline(&mut self, key: &OperationKey, now: i64) -> Result<(), Refusal> {
        let record = self.operations.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
        record.decline(now)?;
        Ok(())
    }

    /// The refusal the transaction `tx` records, as the record holds it, the units it names among it: what a repeat of it is recorded by.
    ///
    /// # Errors
    /// `ActWithoutAction` when the audit vouches for no refusal of that transaction.
    pub(crate) fn refusal_of(&self, tx: Uuid) -> Result<&Refused, Refusal> {
        let (_asked, recorded) = self.refused.get(&tx).and_then(|id| self.triggers.get(id)).ok_or(Refusal::ActWithoutAction)?;
        match recorded {
            Recorded::Answered { outcome: Outcome::Refused(done), transaction: _ } => Ok(done),
            Recorded::Answered { outcome: Outcome::Applied(_) | Outcome::Repeated(_) | Outcome::Unproven(_), transaction: _ } | Recorded::Unvouched => Err(Refusal::ActWithoutAction),
        }
    }

    /// Where an ask under a key that applied or was declined stands: the key's first ask made again is answered with what was recorded of
    /// it, whatever ids the engine issued to the retry (`Command::rehashed`, under the first ask's transaction); a later ask of the key
    /// sent again as it was signed, with what was recorded of that one; any other is refused `JG413`. One hash is made, whatever the
    /// number of asks the key saw. A first ask the audit vouches for no outcome of holds no transaction to hash under, so only the ask
    /// as it was signed is known to be it.
    ///
    /// # Errors
    /// `ActWithoutAction` when the audit vouches for no outcome of the ask repeated; `StoredTriggerGone` when the record names a trigger
    /// the writer's memory does not hold; the refusals of `Command::rehashed`.
    fn standing_under(&self, record: &OperationRecord, trigger: &Proven, command: &Command) -> Result<Standing, Refusal> {
        let (_primary, first) = record.trigger_of(record.primary()).and_then(|id| self.triggers.get(&id)).ok_or(Refusal::StoredTriggerGone)?;
        match first {
            Recorded::Answered { outcome, transaction } if record.repeats_primary(&command.rehashed(trigger, *transaction)?) => return Ok(Standing::Repeat(outcome.clone())),
            Recorded::Answered { outcome: _, transaction: _ } | Recorded::Unvouched => {}
        }
        match record.trigger_of(&Asked::of(trigger)) {
            Some(id) => match self.triggers.get(&id) {
                Some((_held, recorded)) => Ok(Standing::Repeat(recorded.answer()?)),
                None => Err(Refusal::StoredTriggerGone),
            },
            None => Ok(Standing::Refuse(Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk))),
        }
    }

    /// Where the trigger stands for this command, decided from what the writer holds of the wall's trigger ids and operation
    /// records at `now`, the recorded outcome of a repeated ask included: no row is read. A trigger id names one act or one repeat
    /// (founder-rulings.md#trigger-and-action, "B is ok.": "a retry of the same command returns its recorded outcome, a
    /// different command under the same trigger is refused"): the same ask under a used id is answered with its record, another
    /// ask is refused with nothing written. Then the operation key (answer 4): the record's state decides; an applied or declined
    /// key returns the same ask's record and refuses another ask (`JG413`); a claimed key is refused `OperationClaimed`; an expired
    /// claim is `Unknown` and refused `OperationClaimUnknown`; a reconciled key is refused `OperationReconciled`. A value-moving ask
    /// with no key is a recorded refusal.
    ///
    /// # Errors
    /// `ActWithoutAction` when the same ask repeats a trigger whose outcome the audit does not vouch for; as `standing_under`.
    pub(crate) fn standing(&self, trigger: &Proven, command: &Command, now: i64) -> Result<Standing, Refusal> {
        let asked = Asked::of(trigger);
        if let Some((held, recorded)) = self.triggers.get(&trigger.id()) {
            return if *held == asked { Ok(Standing::Repeat(recorded.answer()?)) } else { Ok(Standing::Unrecorded(TriggerRefusal::TriggerUsedForAnotherAsk)) };
        }
        match trigger.custom() {
            Custom::Absent if command.moves_value() => Ok(Standing::Refuse(Cause::Trigger(TriggerRefusal::ValueAskWithoutCustomKey))),
            Custom::Absent => Ok(Standing::Free),
            Custom::Key(text) => {
                let key = OperationKey::new(trigger.origin(), text)?;
                match self.operations.get(&key) {
                    None => Ok(Standing::Free),
                    Some(record) => match record.state_at(now) {
                        OperationState::Claimed => Ok(Standing::Unrecorded(TriggerRefusal::OperationClaimed)),
                        OperationState::Unknown => Ok(Standing::Unrecorded(TriggerRefusal::OperationClaimUnknown)),
                        OperationState::Reconciled => Ok(Standing::Unrecorded(TriggerRefusal::OperationReconciled)),
                        OperationState::Applied | OperationState::Declined => self.standing_under(record, trigger, command),
                    },
                }
            }
        }
    }
}

/// The lookups of the rows an act node's members are derived from (`act_members`), each a select built by sea-query in its own
/// call (a sea-query expression is not `Send`, so none is held across a database wait), held to the wall by `Wall::holds`.
impl Work {
    /// The header of one transaction.
    fn header_of(&self, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(Header::<Cause, Read>::columns())
                .from(TransactionColumn::Table)
                .and_where(wall::holds(self.wall(), TransactionColumn::Wall))
                .and_where(Expr::col(TransactionColumn::Id).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }

    /// The node versions one transaction made.
    fn node_versions_of(&self, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(node::VersionRow::<Read>::columns())
                .from(NodeVersionColumn::Table)
                .and_where(wall::holds(self.wall(), NodeVersionColumn::Wall))
                .and_where(Expr::col(NodeVersionColumn::Tx).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }

    /// The unit versions one transaction made.
    fn versions_of(&self, transaction: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(VersionRow::<Read>::columns())
                .from(VersionColumn::Table)
                .and_where(wall::holds(self.wall(), VersionColumn::Wall))
                .and_where(Expr::col(VersionColumn::Tx).eq(Expr::val(Cell::Id(transaction).value())))
                .to_owned(),
        )
    }
}

/// The members of an act's node, derived from the rows of the act and never read from membership rows (docs/design.md,
/// section 3: "Members derived from the transaction's changes"): its trigger, its action, its transaction and each unit its
/// transaction made a version of, each read by a key (the node, the transaction).
impl Work {
    fn act_node_of(&self, node: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(action::node::Row::<Cause, Read>::columns())
                .from(ActNodeColumn::Table)
                .and_where(wall::holds(self.wall(), ActNodeColumn::Wall))
                .and_where(Expr::col(ActNodeColumn::Node).eq(Expr::val(Cell::Id(node).value())))
                .to_owned(),
        )
    }

    /// The members of the act node `node`, in a fixed order: trigger, action, transaction, then the units in version order.
    ///
    /// # Errors
    /// The database's refusal; `NodeUnknown` when `node` is no act node of the wall.
    pub(crate) async fn act_members(&mut self, node: Uuid) -> Result<Vec<Member>, Refusal> {
        let acts: Vec<action::node::Row<Cause, Read>> = self.select(self.act_node_of(node)?).await?;
        let act = acts.into_iter().next().ok_or(NodeRefusal::NodeUnknown)?;
        let headers: Vec<Header<Cause, Read>> = self.select(self.header_of(act.transaction())?).await?;
        let header = headers.into_iter().next().ok_or(NodeRefusal::NodeUnknown)?;
        let actions: Vec<action::Row<Read>> = self.select(self.action_at(node)?).await?;
        let mut versions: Vec<VersionRow<Read>> = self.select(self.versions_of(header.id())?).await?;
        VersionRow::<Read>::in_sealed_order(&mut versions);
        let mut members = vec![Member::Trigger(header.trigger())];
        members.extend(actions.iter().map(|action| Member::Action(action.id())));
        members.push(Member::Transaction(header.id()));
        members.extend(versions.iter().map(|row| Member::Record(row.unit())));
        // A node whose facts the act changed (a later version under its transaction) is a member, as the act made it
        // (`Act::begin_linking`); the nodes the act began (their first version) are not.
        let mut changed: Vec<node::VersionRow<Read>> = self.select(self.node_versions_of(header.id())?).await?;
        changed.retain(|row| row.version() != version::FIRST);
        changed.sort_by_key(node::VersionRow::<Read>::node);
        members.extend(changed.iter().map(|row| Member::Node(row.node())));
        Ok(members)
    }

    fn action_at(&self, node: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(<::action::Row as Stored>::columns())
                .from(ActionColumn::Table)
                .and_where(wall::holds(self.wall(), ActionColumn::Wall))
                .and_where(Expr::col(ActionColumn::Node).eq(Expr::val(Cell::Id(node).value())))
                .to_owned(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, Recorded, Standing, Used};
    use crate::command::Command;
    use crate::operation::OperationState;
    use crate::refusal::Refusal;
    use base::fact::Facts;
    use base::id::{self, Uuid};
    use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
    use support::failure::{Failure, same};
    use trigger::Proven;
    use trigger::claim::{Claim, Custom, Named, Received};
    use trigger::refusal::Refusal as TriggerRefusal;
    use trigger::source::{By, Caused};

    /// A proven caused trigger of `wall` with id `id`, operation key `key`, agent `agent` and action `action` over `payload`.
    fn proven(wall: Uuid, id: Uuid, key: &str, agent: Uuid, action: Uuid, payload: [u8; 32], at: i64) -> Result<Proven, Failure> {
        let named = move |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => action,
        };
        let claim = Claim::started(named, payload, Custom::Key(key.to_owned()))?;
        let caused = Caused::new("tick", 1, By::Time(1))?;
        Ok(Proven::caused(claim, caused, at, Facts::None)?)
    }

    /// A command with no moves, as the writer's standing check reads it.
    fn command(wall: Uuid) -> Result<Command, Failure> {
        let (key, signature) = (id::issue(), [0_u8; 64]);
        let received = Received::restored(wall, move |name| match name {
            Named::Wall => wall,
            Named::Id | Named::Agent | Named::Action => id::issue(),
        }, [7_u8; 32], Custom::Absent, key, &signature)?;
        Ok(Command::new(received, String::from("the writer's standing test"), Vec::new())?)
    }

    /// An unvouched claim under an operation key is held by the engine as claimed, becomes unknown when the owner's window passes,
    /// and is then reconciled to a closed key; every later resend is refused and never runs the ask again.
    #[test]
    fn correct_an_unvouched_claim_becomes_unknown_on_expiry_and_reconciles_to_a_closed_key() -> Result<(), Failure> {
        let (wall, agent, action, payload) = (id::issue(), id::issue(), id::issue(), [7_u8; 32]);
        let first = proven(wall, id::issue(), "op-once", agent, action, payload, 1_000)?;
        let retry = proven(wall, id::issue(), "op-once", agent, action, payload, 1_000)?;
        let command = command(wall)?;
        let mut used = Used::none();
        same("a fresh operation key", &used.standing(&first, &command, 1_000)?, &Standing::Free)?;
        used.spend(first.id(), first.origin(), first.custom(), Asked::of(&first), Recorded::Unvouched, 1_000)?;
        same("the held claim", &used.standing(&retry, &command, 1_000)?, &Standing::Unrecorded(TriggerRefusal::OperationClaimed))?;
        let deadline = 1_000_i64.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or_else(|| Failure::overflow("the claim deadline"))?;
        same("the expired claim", &used.standing(&retry, &command, deadline)?, &Standing::Unrecorded(TriggerRefusal::OperationClaimUnknown))?;
        let key = trigger::claim::OperationKey::new(wall, "op-once")?;
        same("the owner's state at expiry", &used.operation_state(&key, deadline), &Some(OperationState::Unknown))?;
        used.reconcile(&key, deadline)?;
        same("the reconciled key", &used.standing(&retry, &command, deadline)?, &Standing::Unrecorded(TriggerRefusal::OperationReconciled))?;
        same("a second reconcile", &used.reconcile(&key, deadline), &Err(Refusal::Trigger(TriggerRefusal::OperationStateRefused)))?;
        same("the reconciled state", &used.operation_state(&key, deadline), &Some(OperationState::Reconciled))
    }
}
