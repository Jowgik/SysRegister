//! Typed transaction effects: reserve, confirm, release, reconciliation and the durable outbox.
//!
//! A caller reserves an effect under its stable `OperationKey` (the origin and the caller's key text, the one identity
//! `trigger::claim::OperationKey` owns), commits its own side, then confirms the effect; a failed side releases it instead.
//! Confirming issues one applied permit, derived from the key and the writer's time, which is consumed once. A claim whose
//! window `base::limits::OPERATION_CLAIM_WINDOW_MICROS` passes becomes `Unknown` by the owner's clock, and is settled once as
//! `Reconciled` or `Declined`. The outbox is the same machine for a delivery: pending, claimed by one owner until a window,
//! delivered, or expired and settled as reconciled or declined. Every transition is written as one append-only row in the kept
//! tables `effect_events` and `outbox_events`, protected by `store::authority`; the writer loads them into memory at its start
//! and appends through its one path. No row is changed or removed, and no other write path exists.

use crate::refusal::Refusal;
use base::id::{self, Uuid};
use base::leaf::Field;
use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Iden;
use std::collections::BTreeMap;
use store::kept::{Column, Kept};
use store::stored::{Cell, Cells, Kind};
use trigger::claim::OperationKey;
use trigger::refusal::Refusal as TriggerRefusal;

/// What the applied permit's id is derived under, apart from every other derived id.
const PERMIT_SEED: &str = "jowgik.effect.permit";

/// The state of one effect under its stable operation key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum EffectState {
    /// The effect is reserved and waits for its application's own commit.
    Reserved,
    /// The effect was confirmed and its applied permit was issued.
    Applied,
    /// The reservation's window passed with no confirmation; the owner does not know whether the application committed.
    Unknown,
    /// The owner settled an unknown effect's outcome; the key is closed.
    Reconciled,
    /// The effect was released, or an unknown effect was declined; the key stays used.
    Declined,
}

/// One allowed move of the effect state model, as a numbered row in the durable table.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum EffectStep {
    /// A new reservation.
    Reserve,
    /// The reservation confirmed, with one applied permit.
    Confirm,
    /// The reservation released before confirmation.
    Release,
    /// The reservation's window passed.
    Expire,
    /// An unknown effect settled by its owner.
    Reconcile,
    /// An unknown effect declined by its owner.
    Decline,
    /// The applied permit consumed once.
    ConsumePermit,
}

base::numbered!(EffectStep, number, TriggerRefusal::OperationStateRefused, Reserve = 1, Confirm = 2, Release = 3, Expire = 4, Reconcile = 5, Decline = 6, ConsumePermit = 7);

/// Whether `now` is at or past the reservation made at `reserved_at`.
#[must_use]
fn expired(reserved_at: i64, now: i64) -> bool {
    match now.checked_sub(reserved_at) {
        Some(elapsed) => elapsed >= OPERATION_CLAIM_WINDOW_MICROS,
        None => false,
    }
}

impl EffectState {
    /// The state after `step`, at `now`, for a reservation held since `reserved_at`.
    ///
    /// # Errors
    /// `OperationStateRefused` when the model does not allow `step` from this state.
    pub fn after(self, step: EffectStep, now: i64, reserved_at: i64) -> Result<Self, TriggerRefusal> {
        match (self, step) {
            (Self::Reserved, EffectStep::Confirm) => Ok(Self::Applied),
            (Self::Reserved, EffectStep::Release) | (Self::Unknown, EffectStep::Decline) => Ok(Self::Declined),
            (Self::Reserved, EffectStep::Expire) => {
                if expired(reserved_at, now) {
                    Ok(Self::Unknown)
                } else {
                    Ok(Self::Reserved)
                }
            }
            (Self::Unknown, EffectStep::Reconcile) => Ok(Self::Reconciled),
            (Self::Applied | Self::Reconciled | Self::Declined, EffectStep::Reserve | EffectStep::Confirm | EffectStep::Release | EffectStep::Expire | EffectStep::Reconcile | EffectStep::Decline | EffectStep::ConsumePermit)
            | (Self::Reserved, EffectStep::Reserve | EffectStep::Reconcile | EffectStep::Decline | EffectStep::ConsumePermit)
            | (Self::Unknown, EffectStep::Reserve | EffectStep::Confirm | EffectStep::Release | EffectStep::Expire | EffectStep::ConsumePermit) => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// The state's one wire word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Reserved => "reserved",
            Self::Applied => "applied",
            Self::Unknown => "unknown",
            Self::Reconciled => "reconciled",
            Self::Declined => "declined",
        }
    }

    /// Whether the state is terminal: no later move leaves it.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        match self {
            Self::Reserved | Self::Unknown => false,
            Self::Applied | Self::Reconciled | Self::Declined => true,
        }
    }

    /// The state of the operation record this effect state matches: reserved is claimed, applied is applied, and the three
    /// remaining words are the operation record's own.
    #[must_use]
    pub const fn operation_state(self) -> crate::operation::OperationState {
        match self {
            Self::Reserved => crate::operation::OperationState::Claimed,
            Self::Applied => crate::operation::OperationState::Applied,
            Self::Unknown => crate::operation::OperationState::Unknown,
            Self::Reconciled => crate::operation::OperationState::Reconciled,
            Self::Declined => crate::operation::OperationState::Declined,
        }
    }
}

/// The engine-issued permit a confirmed effect gives: single-use, tied to its stable key, derived from the key and the
/// writer's time so a replay derives the same one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedPermit {
    id: Uuid,
    issued_at: i64,
    consumed_at: Option<i64>,
}

impl AppliedPermit {
    /// The permit's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The writer's time the permit was issued.
    #[must_use]
    pub const fn issued_at(&self) -> i64 {
        self.issued_at
    }

    /// The writer's time the permit was consumed, when it was.
    #[must_use]
    pub const fn consumed_at(&self) -> Option<i64> {
        self.consumed_at
    }

    /// Whether the permit was consumed; a consumed permit takes no second use.
    #[must_use]
    pub const fn is_consumed(&self) -> bool {
        self.consumed_at.is_some()
    }

    /// Consumes the permit once.
    ///
    /// # Errors
    /// `OperationStateRefused` when it was already consumed.
    pub fn consume(&mut self, at: i64) -> Result<(), TriggerRefusal> {
        if self.consumed_at.is_some() {
            return Err(TriggerRefusal::OperationStateRefused);
        }
        self.consumed_at = Some(at);
        Ok(())
    }
}

/// One effect under its stable operation key, as the writer's memory holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectRecord {
    key: OperationKey,
    state: EffectState,
    agent: Uuid,
    reserved_at: i64,
    permit: Option<AppliedPermit>,
}

impl EffectRecord {
    /// A new reservation under `key`, reserved by `agent` at `reserved_at`.
    #[must_use]
    pub fn reserved(key: OperationKey, agent: Uuid, reserved_at: i64) -> Self {
        Self { key, state: EffectState::Reserved, agent, reserved_at, permit: None }
    }

    /// The stable key.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The agent that reserved the effect.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The writer's time the effect was reserved.
    #[must_use]
    pub const fn reserved_at(&self) -> i64 {
        self.reserved_at
    }

    /// The state as recorded, with no expiry comparison made.
    #[must_use]
    pub fn state(&self) -> EffectState {
        self.state.clone()
    }

    /// The state at `now`: a reservation past its window is `Unknown` by the owner's time.
    #[must_use]
    pub fn state_at(&self, now: i64) -> EffectState {
        match self.state {
            EffectState::Reserved if expired(self.reserved_at, now) => EffectState::Unknown,
            EffectState::Reserved | EffectState::Applied | EffectState::Unknown | EffectState::Reconciled | EffectState::Declined => self.state.clone(),
        }
    }

    /// The applied permit, when confirmation issued it.
    #[must_use]
    pub const fn permit(&self) -> Option<&AppliedPermit> {
        self.permit.as_ref()
    }

    /// The applied permit's id, when one was issued.
    #[must_use]
    pub fn permit_id(&self) -> Option<Uuid> {
        self.permit.as_ref().map(|held| held.id)
    }

    /// Whether the applied permit was consumed.
    #[must_use]
    pub fn permit_consumed(&self) -> bool {
        self.permit.as_ref().is_some_and(AppliedPermit::is_consumed)
    }

    /// Confirms the reservation at `at`, moving it to `Applied` and issuing its single-use applied permit.
    ///
    /// # Errors
    /// `OperationStateRefused` when the effect is not reserved; the abstract unit's refusal of the permit's derivation.
    pub fn confirm(&mut self, at: i64) -> Result<Uuid, TriggerRefusal> {
        let next = self.state.clone().after(EffectStep::Confirm, at, self.reserved_at)?;
        let permit = id::derived(PERMIT_SEED, &[Field::Id(self.key.origin()), Field::Text(self.key.text().into())], at).map_err(TriggerRefusal::Unit)?;
        self.state = next;
        self.permit = Some(AppliedPermit { id: permit, issued_at: at, consumed_at: None });
        Ok(permit)
    }

    /// Releases the reservation at `at`, moving it to `Declined`.
    ///
    /// # Errors
    /// `OperationStateRefused` when the effect is not reserved.
    pub fn release(&mut self, at: i64) -> Result<(), TriggerRefusal> {
        let next = self.state.clone().after(EffectStep::Release, at, self.reserved_at)?;
        self.state = next;
        Ok(())
    }

    /// The owner's expiry at `now`: a reservation at or past its window becomes `Unknown`; a reservation before it stays.
    ///
    /// # Errors
    /// `OperationStateRefused` when the effect is not reserved.
    pub fn expire(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state {
            EffectState::Reserved => {
                let next = self.state.clone().after(EffectStep::Expire, now, self.reserved_at)?;
                self.state = next;
                Ok(())
            }
            EffectState::Applied | EffectState::Unknown | EffectState::Reconciled | EffectState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Settles an unknown effect as reconciled: only an unknown effect (a reservation whose window passed included) may be
    /// reconciled, and the key never runs again.
    ///
    /// # Errors
    /// `OperationStateRefused` for an effect that is not unknown at `now`.
    pub fn reconcile(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            EffectState::Unknown => {
                if self.state == EffectState::Reserved {
                    self.expire(now)?;
                }
                self.state = EffectState::Reconciled;
                Ok(())
            }
            EffectState::Reserved | EffectState::Applied | EffectState::Reconciled | EffectState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Declines an unknown effect without confirming it; the key stays used.
    ///
    /// # Errors
    /// `OperationStateRefused` for an effect that is not unknown at `now`.
    pub fn decline(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            EffectState::Unknown => {
                if self.state == EffectState::Reserved {
                    self.expire(now)?;
                }
                self.state = EffectState::Declined;
                Ok(())
            }
            EffectState::Reserved | EffectState::Applied | EffectState::Reconciled | EffectState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Consumes the applied permit once, for this key and permit only.
    ///
    /// # Errors
    /// `OperationStateRefused` when the effect is not applied, the permit is another's, it was never issued, or it was consumed.
    pub fn consume_permit(&mut self, permit: Uuid, at: i64) -> Result<(), TriggerRefusal> {
        match (self.state.clone(), self.permit.as_mut()) {
            (EffectState::Applied, Some(held)) if held.id == permit => held.consume(at),
            (EffectState::Applied, Some(_) | None) | (EffectState::Reserved | EffectState::Unknown | EffectState::Reconciled | EffectState::Declined, _) => {
                Err(TriggerRefusal::OperationStateRefused)
            }
        }
    }
}

/// A step of the durable effect table, as its row stores it. The state moves are `EffectStep`; this row also carries each move
/// with its actor, and a reservation and a permit's consumption are rows too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectColumn {
    /// The wall the effect belongs to.
    Wall,
    /// The origin of the stable operation key.
    Origin,
    /// The caller's stable key text.
    KeyText,
    /// The step's number.
    Step,
    /// The agent that made the step.
    Agent,
    /// The applied permit, present on a confirmation and its consumption.
    Permit,
    /// The writer's time of the step.
    At,
}

impl Iden for EffectColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => "wall",
            Self::Origin => "origin",
            Self::KeyText => "key_text",
            Self::Step => "step",
            Self::Agent => "agent",
            Self::Permit => "permit_id",
            Self::At => "at",
        }
    }
}

/// One durable effect event row, appended once and read back in append order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectEventRow {
    wall: Uuid,
    key: OperationKey,
    step: EffectStep,
    agent: Uuid,
    permit: Option<Uuid>,
    at: i64,
}

impl EffectEventRow {
    /// The row of `step` under `key` on `wall`, made by `agent` at `at`, with `permit` where the step names one.
    pub(crate) fn new(wall: Uuid, key: OperationKey, step: EffectStep, agent: Uuid, permit: Option<Uuid>, at: i64) -> Self {
        Self { wall, key, step, agent, permit, at }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The stable key.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The step.
    #[must_use]
    pub const fn step(&self) -> &EffectStep {
        &self.step
    }

    /// The agent that made the step.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The applied permit the step names, when it names one.
    #[must_use]
    pub const fn permit(&self) -> Option<Uuid> {
        self.permit
    }

    /// The writer's time of the step.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }
}

impl Kept for EffectEventRow {
    type Column = EffectColumn;
    type Refusal = Refusal;
    type Lookups = ([EffectColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::EffectEvents;

    fn lookups() -> Self::Lookups {
        ([EffectColumn::Wall],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(EffectColumn::Wall, Kind::Id),
            Column::always(EffectColumn::Origin, Kind::Id),
            Column::always(EffectColumn::KeyText, Kind::Text),
            Column::always(EffectColumn::Step, Kind::Int),
            Column::always(EffectColumn::Agent, Kind::Id),
            Column::may_be_absent(EffectColumn::Permit, Kind::Id),
            Column::always(EffectColumn::At, Kind::Time),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let text = base::text::column(self.key.text())?;
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.key.origin()),
            Cell::Text(text.to_owned()),
            Cell::Int(self.step.number()),
            Cell::Id(self.agent),
            match self.permit {
                Some(permit) => Cell::Id(permit),
                None => Cell::Absent(Kind::Id),
            },
            Cell::Time(self.at),
        ])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&EffectColumn::Wall)?;
        let origin = cells.id(&EffectColumn::Origin)?;
        let text = cells.text(&EffectColumn::KeyText)?;
        let key = OperationKey::new(origin, text)?;
        let step = EffectStep::from_number(cells.int(&EffectColumn::Step)?)?;
        let agent = cells.id(&EffectColumn::Agent)?;
        let permit = cells.id_or_absent(&EffectColumn::Permit)?;
        let at = cells.time(&EffectColumn::At)?;
        Ok(Self { wall, key, step, agent, permit, at })
    }
}

/// The state of one outbox row under its stable key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutboxState {
    /// The outbox row waits for a delivery owner.
    Pending,
    /// One owner claimed the row until its claim's window ends.
    Claimed,
    /// The delivery completed.
    Delivered,
    /// The claim's window passed with no completion; the owner does not know whether the effect happened.
    Unknown,
    /// The owner settled an unknown delivery as reconciled; the key is closed.
    Reconciled,
    /// The delivery was declined, or an unknown one was declined; the key stays used.
    Declined,
}

impl OutboxState {
    /// The state's one wire word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed => "claimed",
            Self::Delivered => "delivered",
            Self::Unknown => "unknown",
            Self::Reconciled => "reconciled",
            Self::Declined => "declined",
        }
    }

    /// Whether the state is terminal: no later move leaves it.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        match self {
            Self::Pending | Self::Claimed | Self::Unknown => false,
            Self::Delivered | Self::Reconciled | Self::Declined => true,
        }
    }

    /// The operation state this outbox state matches: pending and claimed are claimed, delivered is applied, and the three
    /// remaining words are the operation record's own.
    #[must_use]
    pub const fn operation_state(self) -> crate::operation::OperationState {
        match self {
            Self::Pending | Self::Claimed => crate::operation::OperationState::Claimed,
            Self::Delivered => crate::operation::OperationState::Applied,
            Self::Unknown => crate::operation::OperationState::Unknown,
            Self::Reconciled => crate::operation::OperationState::Reconciled,
            Self::Declined => crate::operation::OperationState::Declined,
        }
    }
}

/// One move of the outbox, as its durable row stores it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum OutboxStep {
    /// A new pending row.
    Enqueue,
    /// One owner claimed the row for a window.
    Claim,
    /// The claiming owner completed the delivery.
    Complete,
    /// The claiming owner released the row back to pending.
    Release,
    /// The claim's window passed.
    Expire,
    /// An unknown delivery settled as reconciled.
    Reconcile,
    /// A delivery declined.
    Decline,
}

base::numbered!(OutboxStep, number, TriggerRefusal::OperationStateRefused, Enqueue = 1, Claim = 2, Complete = 3, Release = 4, Expire = 5, Reconcile = 6, Decline = 7);

/// One outbox row under its stable key, as the writer's memory holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxRecord {
    key: OperationKey,
    state: OutboxState,
    enqueued_at: i64,
    owner: Option<Uuid>,
    claimed_until: Option<i64>,
    decided_at: Option<i64>,
}

impl OutboxRecord {
    /// A new pending outbox row under `key`, enqueued at `enqueued_at`.
    #[must_use]
    pub fn enqueued(key: OperationKey, enqueued_at: i64) -> Self {
        Self { key, state: OutboxState::Pending, enqueued_at, owner: None, claimed_until: None, decided_at: None }
    }

    /// The stable key.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The state as recorded.
    #[must_use]
    pub fn state(&self) -> OutboxState {
        self.state.clone()
    }

    /// The writer's time the row was enqueued.
    #[must_use]
    pub const fn enqueued_at(&self) -> i64 {
        self.enqueued_at
    }

    /// The owner of the live claim, when one stands.
    #[must_use]
    pub const fn owner(&self) -> Option<Uuid> {
        self.owner
    }

    /// The writer's time the live claim ends, when one stands.
    #[must_use]
    pub const fn claimed_until(&self) -> Option<i64> {
        self.claimed_until
    }

    /// The writer's time the row was completed, reconciled or declined, when decided.
    #[must_use]
    pub const fn decided_at(&self) -> Option<i64> {
        self.decided_at
    }

    /// The state at `now`: a claim past its window is `Unknown` by the owner's clock.
    #[must_use]
    pub fn state_at(&self, now: i64) -> OutboxState {
        match self.state {
            OutboxState::Claimed => match self.claimed_until {
                Some(until) if now >= until => OutboxState::Unknown,
                Some(_) | None => OutboxState::Claimed,
            },
            OutboxState::Pending | OutboxState::Delivered | OutboxState::Unknown | OutboxState::Reconciled | OutboxState::Declined => self.state.clone(),
        }
    }

    /// Claims the pending row for `owner` at `now`, for one claim window.
    ///
    /// # Errors
    /// `OperationStateRefused` when the row is not pending, or is claimed by another owner; the abstract unit's refusal when
    /// the claim's end does not fit its time.
    pub fn claim(&mut self, owner: Uuid, now: i64) -> Result<bool, TriggerRefusal> {
        match self.state_at(now) {
            OutboxState::Pending => {
                let until = now.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or(TriggerRefusal::Unit(UnitRefusal::ClockBeyondRange))?;
                self.state = OutboxState::Claimed;
                self.owner = Some(owner);
                self.claimed_until = Some(until);
                Ok(true)
            }
            OutboxState::Claimed => {
                if self.owner == Some(owner) {
                    Ok(false)
                } else {
                    Err(TriggerRefusal::OperationStateRefused)
                }
            }
            OutboxState::Unknown | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Completes the delivery at `now` by its claiming `owner`.
    ///
    /// # Errors
    /// `OperationStateRefused` when no live claim of `owner` stands.
    pub fn complete(&mut self, owner: Uuid, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OutboxState::Claimed if self.owner == Some(owner) => {
                self.state = OutboxState::Delivered;
                self.decided_at = Some(now);
                self.claimed_until = None;
                Ok(())
            }
            OutboxState::Pending | OutboxState::Claimed | OutboxState::Unknown | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => {
                Err(TriggerRefusal::OperationStateRefused)
            }
        }
    }

    /// Releases the live claim at `now` back to `Pending`, by its claiming `owner`.
    ///
    /// # Errors
    /// `OperationStateRefused` when no live claim of `owner` stands.
    pub fn release(&mut self, owner: Uuid, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OutboxState::Claimed if self.owner == Some(owner) => {
                self.state = OutboxState::Pending;
                self.owner = None;
                self.claimed_until = None;
                Ok(())
            }
            OutboxState::Pending | OutboxState::Claimed | OutboxState::Unknown | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => {
                Err(TriggerRefusal::OperationStateRefused)
            }
        }
    }

    /// The owner's expiry at `now`: a claim at or past its window becomes `Unknown`; whether it moved is given back.
    ///
    /// # Errors
    /// `OperationStateRefused` when the row is not claimed.
    pub fn expire(&mut self, now: i64) -> Result<bool, TriggerRefusal> {
        match self.state {
            OutboxState::Claimed => {
                if self.state_at(now) == OutboxState::Unknown {
                    self.state = OutboxState::Unknown;
                    self.decided_at = Some(now);
                    Ok(true)
                } else {
                    Ok(false)
                }
            }
            OutboxState::Pending | OutboxState::Unknown | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Settles the unknown delivery as reconciled.
    ///
    /// # Errors
    /// `OperationStateRefused` when the row is not unknown at `now`.
    pub fn reconcile(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OutboxState::Unknown => {
                if self.state == OutboxState::Claimed {
                    let _moved = self.expire(now)?;
                }
                self.state = OutboxState::Reconciled;
                self.decided_at = Some(now);
                Ok(())
            }
            OutboxState::Pending | OutboxState::Claimed | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Declines the delivery: a pending row or an unknown one is declined; an applied or live claimed row is not.
    ///
    /// # Errors
    /// `OperationStateRefused` when the row is claimed, delivered, reconciled or declined.
    pub fn decline(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OutboxState::Pending => {
                self.state = OutboxState::Declined;
                self.decided_at = Some(now);
                Ok(())
            }
            OutboxState::Unknown => {
                if self.state == OutboxState::Claimed {
                    let _moved = self.expire(now)?;
                }
                self.state = OutboxState::Declined;
                self.decided_at = Some(now);
                Ok(())
            }
            OutboxState::Claimed | OutboxState::Delivered | OutboxState::Reconciled | OutboxState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }
}

/// The outbox table's columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutboxColumn {
    /// The wall the outbox row belongs to.
    Wall,
    /// The origin of the stable operation key.
    Origin,
    /// The caller's stable key text.
    KeyText,
    /// The step's number.
    Step,
    /// The actor or the claiming owner of the step, absent for an engine expiry.
    Owner,
    /// The writer's time the claim ends, present on a claim.
    Until,
    /// The writer's time of the step.
    At,
}

impl Iden for OutboxColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Wall => "wall",
            Self::Origin => "origin",
            Self::KeyText => "key_text",
            Self::Step => "step",
            Self::Owner => "owner_id",
            Self::Until => "claimed_until",
            Self::At => "at",
        }
    }
}

/// One durable outbox event row, appended once and read back in append order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxEventRow {
    wall: Uuid,
    key: OperationKey,
    step: OutboxStep,
    owner: Option<Uuid>,
    until: Option<i64>,
    at: i64,
}

impl OutboxEventRow {
    /// The row of `step` under `key` on `wall` at `at`, naming `owner` and `until` where the step has them.
    pub(crate) fn new(wall: Uuid, key: OperationKey, step: OutboxStep, owner: Option<Uuid>, until: Option<i64>, at: i64) -> Self {
        Self { wall, key, step, owner, until, at }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The stable key.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The step.
    #[must_use]
    pub const fn step(&self) -> &OutboxStep {
        &self.step
    }

    /// The owner or actor of the step, when it names one.
    #[must_use]
    pub const fn owner(&self) -> Option<Uuid> {
        self.owner
    }

    /// The writer's time the claim ends, present on a claim.
    #[must_use]
    pub const fn until(&self) -> Option<i64> {
        self.until
    }

    /// The writer's time of the step.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }
}

impl Kept for OutboxEventRow {
    type Column = OutboxColumn;
    type Refusal = Refusal;
    type Lookups = ([OutboxColumn; 1],);
    const TABLE: store::table::Kept = store::table::Kept::OutboxEvents;

    fn lookups() -> Self::Lookups {
        ([OutboxColumn::Wall],)
    }

    fn columns() -> Vec<Column<Self::Column>> {
        vec![
            Column::always(OutboxColumn::Wall, Kind::Id),
            Column::always(OutboxColumn::Origin, Kind::Id),
            Column::always(OutboxColumn::KeyText, Kind::Text),
            Column::always(OutboxColumn::Step, Kind::Int),
            Column::may_be_absent(OutboxColumn::Owner, Kind::Id),
            Column::may_be_absent(OutboxColumn::Until, Kind::Time),
            Column::always(OutboxColumn::At, Kind::Time),
        ]
    }

    fn added_columns() -> Vec<Column<Self::Column>> {
        Vec::new()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let text = base::text::column(self.key.text())?;
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.key.origin()),
            Cell::Text(text.to_owned()),
            Cell::Int(self.step.number()),
            match self.owner {
                Some(owner) => Cell::Id(owner),
                None => Cell::Absent(Kind::Id),
            },
            match self.until {
                Some(until) => Cell::Time(until),
                None => Cell::Absent(Kind::Time),
            },
            Cell::Time(self.at),
        ])
    }

    fn read(cells: &dyn Cells<Self::Column>) -> Result<Self, Self::Refusal> {
        let wall = cells.id(&OutboxColumn::Wall)?;
        let origin = cells.id(&OutboxColumn::Origin)?;
        let text = cells.text(&OutboxColumn::KeyText)?;
        let key = OperationKey::new(origin, text)?;
        let step = OutboxStep::from_number(cells.int(&OutboxColumn::Step)?)?;
        let owner = cells.id_or_absent(&OutboxColumn::Owner)?;
        let until = cells.time_or_absent(&OutboxColumn::Until)?;
        let at = cells.time(&OutboxColumn::At)?;
        Ok(Self { wall, key, step, owner, until, at })
    }
}

/// One typed act on an effect or on its outbox row, taken by the writer's one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectAct {
    /// Reserve an effect under its stable key.
    Reserve {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that reserves it.
        agent: Uuid,
    },
    /// Confirm the reservation and issue its applied permit.
    Confirm {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that confirms it.
        agent: Uuid,
    },
    /// Release the reservation before confirmation.
    Release {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that releases it.
        agent: Uuid,
    },
    /// Settle an unknown effect as reconciled.
    Reconcile {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that reconciles it.
        agent: Uuid,
    },
    /// Decline an unknown effect.
    Decline {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that declines it.
        agent: Uuid,
    },
    /// Consume the applied permit once.
    ConsumePermit {
        /// The stable operation key.
        key: OperationKey,
        /// The permit issued by confirmation.
        permit: Uuid,
        /// The agent that consumes it.
        agent: Uuid,
    },
    /// Enqueue an outbox row under its stable key.
    OutboxEnqueue {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that enqueues it.
        agent: Uuid,
    },
    /// Claim a pending outbox row for one owner and one claim window.
    OutboxClaim {
        /// The stable operation key.
        key: OperationKey,
        /// The claiming owner.
        owner: Uuid,
    },
    /// Complete a claimed outbox row by its owner.
    OutboxComplete {
        /// The stable operation key.
        key: OperationKey,
        /// The claiming owner.
        owner: Uuid,
    },
    /// Release a claimed outbox row back to pending by its owner.
    OutboxRelease {
        /// The stable operation key.
        key: OperationKey,
        /// The claiming owner.
        owner: Uuid,
    },
    /// Expire a claim whose window has passed, by the owner's clock.
    OutboxExpire {
        /// The stable operation key.
        key: OperationKey,
    },
    /// Settle an unknown outbox row as reconciled.
    OutboxReconcile {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that reconciles it.
        agent: Uuid,
    },
    /// Decline a pending or unknown outbox row.
    OutboxDecline {
        /// The stable operation key.
        key: OperationKey,
        /// The agent that declines it.
        agent: Uuid,
    },
}

impl EffectAct {
    /// The stable operation key every act carries, whose origin must be the wall the writer serves.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        match self {
            Self::Reserve { key, .. }
            | Self::Confirm { key, .. }
            | Self::Release { key, .. }
            | Self::Reconcile { key, .. }
            | Self::Decline { key, .. }
            | Self::ConsumePermit { key, .. }
            | Self::OutboxEnqueue { key, .. }
            | Self::OutboxClaim { key, .. }
            | Self::OutboxComplete { key, .. }
            | Self::OutboxRelease { key, .. }
            | Self::OutboxExpire { key }
            | Self::OutboxReconcile { key, .. }
            | Self::OutboxDecline { key, .. } => key,
        }
    }
}

/// One row the writer appends for an act, or none when the act changed nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectChange {
    /// One effect event row.
    Effect(EffectEventRow),
    /// One outbox event row.
    Outbox(OutboxEventRow),
    /// The act was already in the state it asks for; nothing is appended.
    Unchanged,
}

/// One outbox row as an answer shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboxAnswer {
    state: OutboxState,
    owner: Option<Uuid>,
    claimed_until: Option<i64>,
}

impl OutboxAnswer {
    /// The outbox state at the writer's time.
    #[must_use]
    pub fn state(&self) -> OutboxState {
        self.state.clone()
    }

    /// The owner of the live claim, when one stands.
    #[must_use]
    pub const fn owner(&self) -> Option<Uuid> {
        self.owner
    }

    /// The writer's time the live claim ends, when one stands.
    #[must_use]
    pub const fn claimed_until(&self) -> Option<i64> {
        self.claimed_until
    }
}

/// What an effect or outbox act answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectAnswer {
    key: OperationKey,
    state: Option<EffectState>,
    permit: Option<Uuid>,
    permit_consumed: bool,
    outbox: Option<OutboxAnswer>,
    at: i64,
}

impl EffectAnswer {
    /// The stable key.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The effect state at the writer's time, when an effect record stands.
    #[must_use]
    pub fn state(&self) -> Option<EffectState> {
        self.state.clone()
    }

    /// The applied permit issued by confirmation, when one was issued.
    #[must_use]
    pub const fn permit(&self) -> Option<Uuid> {
        self.permit
    }

    /// Whether the applied permit was consumed.
    #[must_use]
    pub const fn permit_consumed(&self) -> bool {
        self.permit_consumed
    }

    /// The outbox row's answer, when one stands.
    #[must_use]
    pub const fn outbox(&self) -> Option<&OutboxAnswer> {
        self.outbox.as_ref()
    }

    /// The writer's time of the act.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }
}

/// The wall's effects and outbox rows, as the writer holds them in memory: one record per stable key, rebuilt from the
/// append-only rows at the writer's start and kept by the writer's own appends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    wall: Uuid,
    records: BTreeMap<OperationKey, EffectRecord>,
    outbox: BTreeMap<OperationKey, OutboxRecord>,
}

impl Effects {
    /// No effect and no outbox row held yet on `wall`.
    #[must_use]
    pub const fn none(wall: Uuid) -> Self {
        Self { wall, records: BTreeMap::new(), outbox: BTreeMap::new() }
    }

    /// The owner of `wall`'s effects rebuilt from the rows kept for the wall, in append order.
    ///
    /// # Errors
    /// `OperationStateRefused` for a row no allowed transition makes; the unit's refusal of a row that disagrees with itself.
    pub fn loaded(wall: Uuid, effect_rows: Vec<EffectEventRow>, outbox_rows: Vec<OutboxEventRow>) -> Result<Self, Refusal> {
        let mut effects = Self::none(wall);
        for row in effect_rows {
            effects.replay_effect(&row)?;
        }
        for row in outbox_rows {
            effects.replay_outbox(&row)?;
        }
        Ok(effects)
    }

    /// The wall this owner serves.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The effect record under `key`, when one stands.
    #[must_use]
    pub fn effect(&self, key: &OperationKey) -> Option<&EffectRecord> {
        self.records.get(key)
    }

    /// The outbox record under `key`, when one stands.
    #[must_use]
    pub fn outbox_record(&self, key: &OperationKey) -> Option<&OutboxRecord> {
        self.outbox.get(key)
    }

    /// Replays one durable effect row into memory.
    fn replay_effect(&mut self, row: &EffectEventRow) -> Result<(), Refusal> {
        let key = row.key().clone();
        match row.step() {
            EffectStep::Reserve => {
                let _earlier = self.records.insert(key, EffectRecord::reserved(row.key().clone(), row.agent(), row.at()));
                Ok(())
            }
            EffectStep::Confirm => {
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                let permit = record.confirm(row.at())?;
                match row.permit() {
                    Some(held) if held == permit => Ok(()),
                    Some(_) | None => Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)),
                }
            }
            EffectStep::Release => {
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.release(row.at())?)
            }
            EffectStep::Expire => {
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.expire(row.at())?)
            }
            EffectStep::Reconcile => {
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.reconcile(row.at())?)
            }
            EffectStep::Decline => {
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.decline(row.at())?)
            }
            EffectStep::ConsumePermit => {
                let permit = row.permit().ok_or(Refusal::Unit(UnitRefusal::StoredKindMismatch))?;
                let record = self.records.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.consume_permit(permit, row.at())?)
            }
        }
    }

    /// Replays one durable outbox row into memory.
    fn replay_outbox(&mut self, row: &OutboxEventRow) -> Result<(), Refusal> {
        let key = row.key().clone();
        match row.step() {
            OutboxStep::Enqueue => {
                let _earlier = self.outbox.insert(key, OutboxRecord::enqueued(row.key().clone(), row.at()));
                Ok(())
            }
            OutboxStep::Claim => {
                let owner = row.owner().ok_or(Refusal::Unit(UnitRefusal::StoredKindMismatch))?;
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                let _moved = record.claim(owner, row.at())?;
                if row.until() == record.claimed_until() { Ok(()) } else { Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) }
            }
            OutboxStep::Complete => {
                let owner = row.owner().ok_or(Refusal::Unit(UnitRefusal::StoredKindMismatch))?;
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.complete(owner, row.at())?)
            }
            OutboxStep::Release => {
                let owner = row.owner().ok_or(Refusal::Unit(UnitRefusal::StoredKindMismatch))?;
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.release(owner, row.at())?)
            }
            OutboxStep::Expire => {
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                let _moved = record.expire(row.at())?;
                Ok(())
            }
            OutboxStep::Reconcile => {
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.reconcile(row.at())?)
            }
            OutboxStep::Decline => {
                let record = self.outbox.get_mut(&key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                Ok(record.decline(row.at())?)
            }
        }
    }

    /// Applies one typed act at `at`: the row to append, when the act moves state, and the answer. A reserve, enqueue or
    /// same-owner claim already held under the key changes nothing and appends no row.
    ///
    /// # Errors
    /// `OperationStateRefused` for a transition the state model does not allow; the abstract unit's refusal of an id or a time.
    pub fn act(&mut self, act: &EffectAct, at: i64) -> Result<(EffectChange, EffectAnswer), Refusal> {
        if act.key().origin() != self.wall {
            return Err(Refusal::Trigger(TriggerRefusal::ClaimOfAnotherWall));
        }
        let change = match act {
            EffectAct::Reserve { key, agent } => {
                if self.records.contains_key(key) {
                    EffectChange::Unchanged
                } else {
                    let row = EffectEventRow::new(self.wall, key.clone(), EffectStep::Reserve, *agent, None, at);
                    let _earlier = self.records.insert(key.clone(), EffectRecord::reserved(key.clone(), *agent, at));
                    EffectChange::Effect(row)
                }
            }
            EffectAct::Confirm { key, agent } => {
                let record = self.records.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                let permit = record.confirm(at)?;
                EffectChange::Effect(EffectEventRow::new(self.wall, key.clone(), EffectStep::Confirm, *agent, Some(permit), at))
            }
            EffectAct::Release { key, agent } => {
                let record = self.records.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.release(at)?;
                EffectChange::Effect(EffectEventRow::new(self.wall, key.clone(), EffectStep::Release, *agent, None, at))
            }
            EffectAct::Reconcile { key, agent } => {
                let record = self.records.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.reconcile(at)?;
                EffectChange::Effect(EffectEventRow::new(self.wall, key.clone(), EffectStep::Reconcile, *agent, None, at))
            }
            EffectAct::Decline { key, agent } => {
                let record = self.records.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.decline(at)?;
                EffectChange::Effect(EffectEventRow::new(self.wall, key.clone(), EffectStep::Decline, *agent, None, at))
            }
            EffectAct::ConsumePermit { key, permit, agent } => {
                let record = self.records.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.consume_permit(*permit, at)?;
                EffectChange::Effect(EffectEventRow::new(self.wall, key.clone(), EffectStep::ConsumePermit, *agent, Some(*permit), at))
            }
            EffectAct::OutboxEnqueue { key, agent } => {
                if self.outbox.contains_key(key) {
                    EffectChange::Unchanged
                } else {
                    let row = OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Enqueue, Some(*agent), None, at);
                    let _earlier = self.outbox.insert(key.clone(), OutboxRecord::enqueued(key.clone(), at));
                    EffectChange::Outbox(row)
                }
            }
            EffectAct::OutboxClaim { key, owner } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                if record.claim(*owner, at)? {
                    let until = record.claimed_until();
                    EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Claim, Some(*owner), until, at))
                } else {
                    EffectChange::Unchanged
                }
            }
            EffectAct::OutboxComplete { key, owner } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.complete(*owner, at)?;
                EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Complete, Some(*owner), None, at))
            }
            EffectAct::OutboxRelease { key, owner } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.release(*owner, at)?;
                EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Release, Some(*owner), None, at))
            }
            EffectAct::OutboxExpire { key } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                if record.expire(at)? {
                    EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Expire, None, None, at))
                } else {
                    EffectChange::Unchanged
                }
            }
            EffectAct::OutboxReconcile { key, agent } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.reconcile(at)?;
                EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Reconcile, Some(*agent), None, at))
            }
            EffectAct::OutboxDecline { key, agent } => {
                let record = self.outbox.get_mut(key).ok_or(Refusal::Trigger(TriggerRefusal::OperationStateRefused))?;
                record.decline(at)?;
                EffectChange::Outbox(OutboxEventRow::new(self.wall, key.clone(), OutboxStep::Decline, Some(*agent), None, at))
            }
        };
        Ok((change, self.answer(act.key(), at)))
    }

    /// The answer of `key` at `now`: its effect state and permit, its outbox row, or both where both stand.
    fn answer(&self, key: &OperationKey, now: i64) -> EffectAnswer {
        let effect = self.records.get(key);
        let outbox = self.outbox.get(key);
        EffectAnswer {
            key: key.clone(),
            state: effect.map(|record| record.state_at(now)),
            permit: effect.and_then(EffectRecord::permit_id),
            permit_consumed: effect.is_some_and(EffectRecord::permit_consumed),
            outbox: outbox.map(|record| OutboxAnswer { state: record.state_at(now), owner: record.owner(), claimed_until: record.claimed_until() }),
            at: now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EffectAct, EffectChange, EffectRecord, EffectState, EffectStep, Effects, OutboxRecord, OutboxState, OutboxStep, PERMIT_SEED};
    use base::id::{self, Uuid};
    use base::leaf::Field;
    use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
    use support::failure::{Failure, same};
    use trigger::claim::OperationKey;
    use trigger::refusal::Refusal as TriggerRefusal;

    fn operation_key(wall: Uuid, text: &str) -> Result<OperationKey, Failure> {
        Ok(OperationKey::new(wall, text)?)
    }

    fn deadline(at: i64) -> Result<i64, Failure> {
        at.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or_else(|| Failure::overflow("the claim deadline"))
    }

    /// The effect state model allows reserved to applied, declined, or expired to unknown, and unknown to reconciled or
    /// declined; every other move is refused with its named code and no state changes.
    #[test]
    fn correct_the_effect_state_model_allows_only_its_named_transitions() -> Result<(), Failure> {
        same("reserved to applied", &EffectState::Reserved.after(EffectStep::Confirm, 1_000, 1_000), &Ok(EffectState::Applied))?;
        same("reserved to declined", &EffectState::Reserved.after(EffectStep::Release, 1_000, 1_000), &Ok(EffectState::Declined))?;
        same("unknown to reconciled", &EffectState::Unknown.after(EffectStep::Reconcile, 1_000, 1_000), &Ok(EffectState::Reconciled))?;
        same("unknown to declined", &EffectState::Unknown.after(EffectStep::Decline, 1_000, 1_000), &Ok(EffectState::Declined))?;
        let refused: Result<EffectState, TriggerRefusal> = Err(TriggerRefusal::OperationStateRefused);
        same("applied to applied", &EffectState::Applied.after(EffectStep::Confirm, 1_000, 1_000), &refused)?;
        same("reconciled to applied", &EffectState::Reconciled.after(EffectStep::Confirm, 1_000, 1_000), &refused)?;
        same("declined to reconciled", &EffectState::Declined.after(EffectStep::Reconcile, 1_000, 1_000), &refused)?;
        same("reserved to reconciled before expiry", &EffectState::Reserved.after(EffectStep::Reconcile, 1_000, 1_000), &refused)?;
        same("the effect state matches its operation state", &EffectState::Applied.operation_state(), &crate::operation::OperationState::Applied)
    }

    /// Reserve, confirm and a single-use permit: confirming twice, consuming twice or consuming another key's permit is refused.
    #[test]
    fn correct_confirm_issues_one_single_use_applied_permit() -> Result<(), Failure> {
        let (wall, agent, other) = (id::issue(), id::issue(), id::issue());
        let key = operation_key(wall, "charge-once")?;
        let mut record = EffectRecord::reserved(key.clone(), agent, 1_000);
        same("a reserved record has no permit", &record.permit_id(), &None)?;
        let permit = record.confirm(1_000)?;
        same("confirm gives applied with a permit", &(record.state(), record.permit_consumed()), &(EffectState::Applied, false))?;
        let expected = id::derived(PERMIT_SEED, &[Field::Id(wall), Field::Text("charge-once".into())], 1_000).map_err(|refused| Failure::unequal("the derived permit id", "an id", &refused))?;
        same("the permit id is derived from its key and time", &permit, &expected)?;
        same("confirming again is refused", &record.confirm(1_001), &Err(TriggerRefusal::OperationStateRefused))?;
        record.consume_permit(permit, 1_002)?;
        same("the permit is consumed once", &record.permit_consumed(), &true)?;
        same("consuming again is refused", &record.consume_permit(permit, 1_003), &Err(TriggerRefusal::OperationStateRefused))?;
        let mut another = EffectRecord::reserved(operation_key(wall, "charge-other")?, other, 1_000);
        let other_permit = another.confirm(1_000)?;
        if other_permit == permit {
            return Err(Failure::unequal("two keys' permits", &"distinct ids", &other_permit));
        }
        same("another key's permit is refused", &record.consume_permit(other_permit, 1_004), &Err(TriggerRefusal::OperationStateRefused))
    }

    /// A reservation past the window becomes unknown, and reconcile or decline settles it once and closes the key.
    #[test]
    fn correct_an_expired_reservation_becomes_unknown_and_settles_once() -> Result<(), Failure> {
        let (wall, agent) = (id::issue(), id::issue());
        let key = operation_key(wall, "reserve-once")?;
        let mut record = EffectRecord::reserved(key, agent, 1_000);
        let end = deadline(1_000)?;
        let before = end.checked_sub(1).ok_or_else(|| Failure::overflow("one before the deadline"))?;
        same("before the window", &record.state_at(before), &EffectState::Reserved)?;
        same("at the window", &record.state_at(end), &EffectState::Unknown)?;
        same("early reconcile is refused", &record.reconcile(1_000), &Err(TriggerRefusal::OperationStateRefused))?;
        record.reconcile(end)?;
        same("the reconciled state", &record.state(), &EffectState::Reconciled)?;
        same("a second reconcile is refused", &record.reconcile(end), &Err(TriggerRefusal::OperationStateRefused))?;
        let other = operation_key(wall, "reserve-decline")?;
        let mut declined = EffectRecord::reserved(other, agent, 1_000);
        declined.decline(end)?;
        same("the declined state", &declined.state(), &EffectState::Declined)
    }

    /// The writer's one act path reserves, confirms, releases and reconciles with durable row changes, keeps duplicates
    /// unchanged, and refuses transitions the state model does not allow.
    #[test]
    fn correct_the_effects_owner_acts_through_its_one_path_and_refuses_wrong_transitions() -> Result<(), Failure> {
        let (wall, agent) = (id::issue(), id::issue());
        let key = operation_key(wall, "effect-act")?;
        let mut effects = Effects::none(wall);
        let (change, answer) = effects.act(&EffectAct::Reserve { key: key.clone(), agent }, 1_000)?;
        same("reserve appends one effect row", &matches!(change, EffectChange::Effect(_)), &true)?;
        same("reserve's answer is reserved", &answer.state(), &Some(EffectState::Reserved))?;
        let (again, _answer) = effects.act(&EffectAct::Reserve { key: key.clone(), agent }, 1_001)?;
        same("a repeated reserve appends nothing", &again, &EffectChange::Unchanged)?;
        let (confirmed, answer) = effects.act(&EffectAct::Confirm { key: key.clone(), agent }, 1_002)?;
        same("confirm appends one effect row", &matches!(confirmed, EffectChange::Effect(_)), &true)?;
        let permit = answer.permit().ok_or_else(|| Failure::missing("the applied permit", "confirm's answer"))?;
        same("confirm's answer is applied", &answer.state(), &Some(EffectState::Applied))?;
        same(
            "releasing an applied effect is refused",
            &effects.act(&EffectAct::Release { key: key.clone(), agent }, 1_003).map(|(change, _answer)| change),
            &Err(crate::refusal::Refusal::Trigger(TriggerRefusal::OperationStateRefused)),
        )?;
        let (consumed, answer) = effects.act(&EffectAct::ConsumePermit { key: key.clone(), permit, agent }, 1_004)?;
        same("consume appends one effect row", &matches!(consumed, EffectChange::Effect(_)), &true)?;
        same("the consumed permit", &answer.permit_consumed(), &true)?;
        same(
            "a second consumption is refused",
            &effects.act(&EffectAct::ConsumePermit { key, permit, agent }, 1_005).map(|(change, _answer)| change),
            &Err(crate::refusal::Refusal::Trigger(TriggerRefusal::OperationStateRefused)),
        )
    }

    /// The outbox claim carries an owner and a window: another owner cannot complete it, the owner can, and expiry settles to
    /// unknown until reconciled or declined; the outbox states match their operation states.
    #[test]
    fn correct_outbox_claim_ownership_expiry_and_settlement() -> Result<(), Failure> {
        let (wall, owner, other) = (id::issue(), id::issue(), id::issue());
        let key = operation_key(wall, "deliver-once")?;
        let mut record = OutboxRecord::enqueued(key, 1_000);
        same("a fresh outbox row is pending", &record.state(), &OutboxState::Pending)?;
        let moved = record.claim(owner, 1_000)?;
        same("the first claim moves the row", &moved, &true)?;
        let end = deadline(1_000)?;
        same("the claim's end is one window after", &record.claimed_until(), &Some(end))?;
        same("another owner cannot complete it", &record.complete(other, 1_001), &Err(TriggerRefusal::OperationStateRefused))?;
        same("another owner claims it no second time", &record.claim(other, 1_001), &Err(TriggerRefusal::OperationStateRefused))?;
        same("a claim past its window is unknown", &record.state_at(end), &OutboxState::Unknown)?;
        let mut complete = record.clone();
        complete.complete(owner, 1_002)?;
        same("the owner's complete delivers it", &complete.state(), &OutboxState::Delivered)?;
        let mut expired = record.clone();
        same("an expired claim moves to unknown", &expired.expire(end)?, &true)?;
        same("expire is refused on unknown", &expired.expire(end), &Err(TriggerRefusal::OperationStateRefused))?;
        expired.reconcile(end)?;
        same("reconcile settles unknown once", &expired.state(), &OutboxState::Reconciled)?;
        let mut declined = record;
        declined.decline(end)?;
        same("declining an expired claim settles it declined", &declined.state(), &OutboxState::Declined)?;
        same("outbox states match operation states", &OutboxState::Delivered.operation_state(), &crate::operation::OperationState::Applied)?;
        same("outbox step numbers read back", &OutboxStep::from_number(OutboxStep::Claim.number()), &Ok(OutboxStep::Claim))
    }
}
