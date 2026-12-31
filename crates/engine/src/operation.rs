//! The typed engine operation record and its one state model.
//!
//! An operation is named by one `OperationKey` (its origin and the caller's stable key text, independent of the trigger id and of
//! any framework call id). Under that key the engine's one owner keeps one record, checked by the writer in its one path
//! (`Used::standing`) and advanced by its one path (`Used::spend`). Its states are `Claimed`, `Applied`, `Unknown`, `Reconciled`
//! and `Declined`; expiry moves a `Claimed` claim to `Unknown` by the owner's comparison of the writer's time with
//! `base::limits::OPERATION_CLAIM_WINDOW_MICROS`, never by a caller's word. There is no default state and no second claim table:
//! the record is made from the triggers, transactions and repeats the wall's record already holds.

use crate::acts::Asked;
use crate::command::Rehashed;
use base::id::Uuid;
use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
use std::collections::BTreeMap;
use trigger::claim::OperationKey;
use trigger::refusal::Refusal as TriggerRefusal;

/// The state of one operation under its engine operation key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperationState {
    /// The operation's claim is held and its outcome is not recorded yet.
    Claimed,
    /// The operation applied; its transaction and versions are in the record.
    Applied,
    /// The claim passed its expiry with no recorded outcome; the engine does not know whether it applied.
    Unknown,
    /// The owner settled an unknown operation's outcome; the key is closed and never runs again.
    Reconciled,
    /// The operation was refused in full, or a reconciliation declined it; the key stays used.
    Declined,
}

/// One allowed move of the operation state model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationStep {
    /// The act applied.
    Apply,
    /// The act was refused, or a reconciliation declined an unknown operation.
    Decline,
    /// The claim's expiry passed with no outcome.
    Expire,
    /// The owner settled an unknown operation's outcome.
    Reconcile,
}

/// Whether `now` is at or past the expiry of a claim made at `claimed_at`.
#[must_use]
fn expired(claimed_at: i64, now: i64) -> bool {
    match now.checked_sub(claimed_at) {
        Some(elapsed) => elapsed >= OPERATION_CLAIM_WINDOW_MICROS,
        None => false,
    }
}

impl OperationState {
    /// The state after `step`, at `now`, for a claim held since `claimed_at`.
    ///
    /// # Errors
    /// `OperationStateRefused` when the state model does not allow `step` from this state; no default state or arm answers for it.
    pub fn after(self, step: OperationStep, now: i64, claimed_at: i64) -> Result<Self, TriggerRefusal> {
        match (self, step) {
            (Self::Claimed, OperationStep::Apply) => Ok(Self::Applied),
            (Self::Claimed | Self::Unknown, OperationStep::Decline) => Ok(Self::Declined),
            (Self::Claimed, OperationStep::Expire) => {
                if expired(claimed_at, now) {
                    Ok(Self::Unknown)
                } else {
                    Ok(Self::Claimed)
                }
            }
            (Self::Unknown, OperationStep::Reconcile) => Ok(Self::Reconciled),
            (Self::Claimed, OperationStep::Reconcile)
            | (Self::Applied | Self::Reconciled | Self::Declined, OperationStep::Apply | OperationStep::Decline | OperationStep::Expire | OperationStep::Reconcile)
            | (Self::Unknown, OperationStep::Apply | OperationStep::Expire) => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// The state's one wire word, for the contract and the answers that show an operation record.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Claimed => "claimed",
            Self::Applied => "applied",
            Self::Unknown => "unknown",
            Self::Reconciled => "reconciled",
            Self::Declined => "declined",
        }
    }

    /// Whether the state is closed: no later move of the model leaves it.
    #[must_use]
    pub const fn is_terminal(self) -> bool {
        match self {
            Self::Claimed | Self::Unknown => false,
            Self::Applied | Self::Reconciled | Self::Declined => true,
        }
    }
}

/// One operation under its key, as the engine's one owner holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationRecord {
    key: OperationKey,
    state: OperationState,
    /// The time the key was first claimed, from which expiry is measured.
    claimed_at: i64,
    /// The first ask that came under the key; its outcome is the operation's state.
    primary: Asked,
    /// Each ask seen under the key, with the first trigger id that asked it.
    asks: BTreeMap<Asked, Uuid>,
}

impl OperationRecord {
    /// A new claim under `key`, its first ask `primary` with trigger `trigger`, at `at`: the one maker of a record whose state is
    /// `Claimed`.
    #[must_use]
    pub fn claimed(key: OperationKey, primary: Asked, trigger: Uuid, at: i64) -> Self {
        let mut asks = BTreeMap::new();
        let _first = asks.insert(primary.clone(), trigger);
        Self { key, state: OperationState::Claimed, claimed_at: at, primary, asks }
    }

    /// The key whose operation this record is.
    #[must_use]
    pub const fn key(&self) -> &OperationKey {
        &self.key
    }

    /// The state as recorded, with no expiry comparison made.
    #[must_use]
    pub fn state(&self) -> OperationState {
        self.state.clone()
    }

    /// The state at `now`: a `Claimed` record whose expiry has passed is `Unknown`, as its owner's time moves it, never a caller's.
    #[must_use]
    pub fn state_at(&self, now: i64) -> OperationState {
        match self.state {
            OperationState::Claimed if expired(self.claimed_at, now) => OperationState::Unknown,
            OperationState::Claimed | OperationState::Applied | OperationState::Unknown | OperationState::Reconciled | OperationState::Declined => self.state.clone(),
        }
    }

    /// The first ask that came under the key.
    #[must_use]
    pub const fn primary(&self) -> &Asked {
        &self.primary
    }

    /// Whether `retry`, hashed under the first ask's transaction, is the first ask that came under the key, made again.
    #[must_use]
    pub(crate) fn repeats_primary(&self, retry: &Rehashed) -> bool {
        retry.repeats(&self.primary)
    }

    /// The first trigger id that asked `asked` under this key.
    #[must_use]
    pub fn trigger_of(&self, asked: &Asked) -> Option<Uuid> {
        self.asks.get(asked).copied()
    }

    /// Records `trigger` as the first trigger of `asked` under this key, keeping the earlier trigger of an ask already held.
    pub fn asked(&mut self, asked: Asked, trigger: Uuid) {
        let _first = self.asks.entry(asked).or_insert(trigger);
    }

    /// Advances the record by `step` at `now`.
    ///
    /// # Errors
    /// `OperationStateRefused` when the state model does not allow `step` from the record's state.
    pub fn step(&mut self, step: OperationStep, now: i64) -> Result<(), TriggerRefusal> {
        let next = self.state.clone().after(step, now, self.claimed_at)?;
        self.state = next;
        Ok(())
    }

    /// The owner's expiry: a `Claimed` record at or past its expiry becomes `Unknown`; another state refuses the step.
    ///
    /// # Errors
    /// `OperationStateRefused` for a record that is not `Claimed`.
    pub fn expire(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state {
            OperationState::Claimed => {
                if expired(self.claimed_at, now) {
                    self.step(OperationStep::Expire, now)
                } else {
                    Ok(())
                }
            }
            OperationState::Applied | OperationState::Unknown | OperationState::Reconciled | OperationState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Settles an unknown operation as reconciled: only an `Unknown` record (a claim whose expiry passed included) may reconcile;
    /// its next act is a new operation key, and the reconciled key never runs again.
    ///
    /// # Errors
    /// `OperationStateRefused` for a record that is not `Unknown` at `now`.
    pub fn reconcile(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OperationState::Unknown => {
                if self.state == OperationState::Claimed {
                    self.step(OperationStep::Expire, now)?;
                }
                self.step(OperationStep::Reconcile, now)
            }
            OperationState::Claimed | OperationState::Applied | OperationState::Reconciled | OperationState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }

    /// Declines an unknown operation without running it: only an `Unknown` record may decline this way; the key stays used and
    /// the next act takes a new operation key.
    ///
    /// # Errors
    /// `OperationStateRefused` for a record that is not `Unknown` at `now`.
    pub fn decline(&mut self, now: i64) -> Result<(), TriggerRefusal> {
        match self.state_at(now) {
            OperationState::Unknown => {
                if self.state == OperationState::Claimed {
                    self.step(OperationStep::Expire, now)?;
                }
                self.step(OperationStep::Decline, now)
            }
            OperationState::Claimed | OperationState::Applied | OperationState::Reconciled | OperationState::Declined => Err(TriggerRefusal::OperationStateRefused),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{OperationRecord, OperationState, OperationStep};
    use crate::acts::Asked;
    use base::id;
    use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
    use support::failure::{Failure, same};
    use trigger::claim::OperationKey;
    use trigger::refusal::Refusal as TriggerRefusal;

    fn record() -> Result<OperationRecord, Failure> {
        let key = OperationKey::new(id::issue(), "operation-once")?;
        Ok(OperationRecord::claimed(key, Asked::new([7_u8; 32], id::issue(), id::issue()), id::issue(), 1_000))
    }

    /// The state model allows claimed to applied, declined, or expired to unknown, and unknown to reconciled or declined; every
    /// other move is refused with its own code and no state changes.
    #[test]
    fn correct_the_operation_state_model_allows_only_its_named_transitions() -> Result<(), Failure> {
        same("claimed to applied", &OperationState::Claimed.after(OperationStep::Apply, 1_000, 1_000), &Ok(OperationState::Applied))?;
        same("claimed to declined", &OperationState::Claimed.after(OperationStep::Decline, 1_000, 1_000), &Ok(OperationState::Declined))?;
        same("unknown to reconciled", &OperationState::Unknown.after(OperationStep::Reconcile, 1_000, 1_000), &Ok(OperationState::Reconciled))?;
        same("unknown to declined", &OperationState::Unknown.after(OperationStep::Decline, 1_000, 1_000), &Ok(OperationState::Declined))?;
        let refused: Result<OperationState, TriggerRefusal> = Err(TriggerRefusal::OperationStateRefused);
        same("applied to applied", &OperationState::Applied.after(OperationStep::Apply, 1_000, 1_000), &refused)?;
        same("reconciled to applied", &OperationState::Reconciled.after(OperationStep::Apply, 1_000, 1_000), &refused)?;
        same("declined to reconciled", &OperationState::Declined.after(OperationStep::Reconcile, 1_000, 1_000), &refused)?;
        same("claimed to reconciled before expiry", &OperationState::Claimed.after(OperationStep::Reconcile, 1_000, 1_000), &refused)
    }

    /// A claim standing past the owner's window is unknown by the engine's clock; before it, the claim stands.
    #[test]
    fn correct_a_claim_expires_to_unknown_by_the_engine_clock() -> Result<(), Failure> {
        let record = record()?;
        let deadline = 1_000_i64.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or_else(|| Failure::overflow("the claim deadline"))?;
        let before = deadline.checked_sub(1).ok_or_else(|| Failure::overflow("one before the deadline"))?;
        same("the claim at its start", &record.state_at(1_000), &OperationState::Claimed)?;
        same("the claim before its expiry", &record.state_at(before), &OperationState::Claimed)?;
        same("the claim at its expiry", &record.state_at(deadline), &OperationState::Unknown)?;
        same("the claim after its expiry", &record.state_at(deadline), &OperationState::Unknown)
    }

    /// Reconciling or declining an unknown operation moves it once and refuses every later move; a claim is reconciled only after
    /// its expiry, and a closed key never runs again.
    #[test]
    fn correct_reconcile_and_decline_settle_only_an_unknown_and_then_close() -> Result<(), Failure> {
        let deadline = 1_000_i64.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or_else(|| Failure::overflow("the claim deadline"))?;
        let mut early = record()?;
        same("reconciling a claim before expiry", &early.reconcile(1_000), &Err(TriggerRefusal::OperationStateRefused))?;
        let mut reconciled = record()?;
        reconciled.reconcile(deadline)?;
        same("the reconciled state", &reconciled.state(), &OperationState::Reconciled)?;
        same("a second reconcile", &reconciled.reconcile(deadline), &Err(TriggerRefusal::OperationStateRefused))?;
        let mut declined = record()?;
        declined.decline(deadline)?;
        same("the declined state", &declined.state(), &OperationState::Declined)?;
        same("applying after decline", &declined.step(OperationStep::Apply, deadline), &Err(TriggerRefusal::OperationStateRefused))?;
        let mut claimed = record()?;
        claimed.step(OperationStep::Apply, deadline)?;
        same("applying a claim gives applied", &claimed.state(), &OperationState::Applied)
    }

    /// Each ask under a key keeps the first trigger that asked it, and the first ask is the primary.
    #[test]
    fn correct_the_record_keeps_each_ask_and_its_first_trigger() -> Result<(), Failure> {
        let mut record = record()?;
        let primary = record.primary().clone();
        let original = record.trigger_of(&primary).ok_or_else(|| Failure::missing("the primary ask's first trigger", &primary))?;
        let trigger = id::issue();
        record.asked(primary.clone(), trigger);
        same("the first trigger kept for a repeated ask", &record.trigger_of(&primary), &Some(original))?;
        let other = Asked::new([8_u8; 32], id::issue(), id::issue());
        same("an ask never seen under the key", &record.trigger_of(&other), &None)?;
        record.asked(other.clone(), trigger);
        same("a later ask under the same key", &record.trigger_of(&other), &Some(trigger))?;
        same("the record's key text", &record.key().text(), &"operation-once")?;
        Ok(())
    }
}
