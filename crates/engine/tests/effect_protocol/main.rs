//! Typed transaction effects: reserve, confirm, release and reconcile under one stable operation key, the single-use applied
//! permit confirmation issues, and the outbox row's claim ownership, expiry and settlement. No assert macro (clippy.toml):
//! each check returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use base::limits::OPERATION_CLAIM_WINDOW_MICROS;
use engine::effect::{EffectAct, EffectChange, EffectState, Effects, OutboxRecord, OutboxState};
use support::failure::{Failure, same};
use trigger::claim::OperationKey;

fn key(wall: Uuid, text: &str) -> Result<OperationKey, Failure> {
    Ok(OperationKey::new(wall, text)?)
}

fn deadline(at: i64) -> Result<i64, Failure> {
    at.checked_add(OPERATION_CLAIM_WINDOW_MICROS).ok_or_else(|| Failure::overflow("the claim window"))
}

#[test]
fn correct_reserve_confirm_consume_and_release_share_the_one_operation_key() -> Result<(), Failure> {
    let (wall, agent) = (id::issue(), id::issue());
    let key = key(wall, "charge-42")?;
    let mut effects = Effects::none(wall);
    let (reserved, answer) = effects.act(&EffectAct::Reserve { key: key.clone(), agent }, 1_000)?;
    same("the reserve row", &matches!(reserved, EffectChange::Effect(_)), &true)?;
    same("the reserved state", &answer.state(), &Some(EffectState::Reserved))?;
    let (confirmed, answer) = effects.act(&EffectAct::Confirm { key: key.clone(), agent }, 1_001)?;
    same("the confirm row", &matches!(confirmed, EffectChange::Effect(_)), &true)?;
    same("the applied state", &answer.state(), &Some(EffectState::Applied))?;
    let permit = answer.permit().ok_or_else(|| Failure::missing("the applied permit", "confirm's answer"))?;
    same("the permit is unused", &answer.permit_consumed(), &false)?;
    let (_done, answer) = effects.act(&EffectAct::ConsumePermit { key: key.clone(), permit, agent }, 1_002)?;
    same("the permit is consumed", &answer.permit_consumed(), &true)?;
    let repeated = effects.act(&EffectAct::ConsumePermit { key, permit, agent }, 1_003).map(|(change, _answer)| change);
    same("a second use of the permit is refused", &repeated.is_err(), &true)
}

#[test]
fn correct_release_closes_the_reservation_and_unknown_settles_once() -> Result<(), Failure> {
    let (wall, agent) = (id::issue(), id::issue());
    let released = key(wall, "release-me")?;
    let mut effects = Effects::none(wall);
    let _reserve = effects.act(&EffectAct::Reserve { key: released.clone(), agent }, 1_000)?;
    let (_row, answer) = effects.act(&EffectAct::Release { key: released.clone(), agent }, 1_001)?;
    same("the released state is declined", &answer.state(), &Some(EffectState::Declined))?;
    let unknown = key(wall, "settle-me")?;
    let _reserve = effects.act(&EffectAct::Reserve { key: unknown.clone(), agent }, 1_000)?;
    let end = deadline(1_000)?;
    let before = end.checked_sub(1).ok_or_else(|| Failure::overflow("one before the window"))?;
    same("before the window the reservation stands", &effects.effect(&unknown).map(|record| record.state_at(before)), &Some(EffectState::Reserved))?;
    let (_row, answer) = effects.act(&EffectAct::Reconcile { key: unknown.clone(), agent }, end)?;
    same("the reconciled state", &answer.state(), &Some(EffectState::Reconciled))?;
    same("a settled key refuses another release", &effects.act(&EffectAct::Release { key: unknown, agent }, end).map(|(change, _answer)| change).is_err(), &true)
}

#[test]
fn correct_outbox_claim_is_owned_until_its_window_and_expires_to_unknown() -> Result<(), Failure> {
    let (wall, owner, other) = (id::issue(), id::issue(), id::issue());
    let key = key(wall, "deliver-99")?;
    let mut effects = Effects::none(wall);
    let (_row, answer) = effects.act(&EffectAct::OutboxEnqueue { key: key.clone(), agent: owner }, 1_000)?;
    same("the enqueued state", &answer.outbox().map(engine::effect::OutboxAnswer::state), &Some(OutboxState::Pending))?;
    let (_row, answer) = effects.act(&EffectAct::OutboxClaim { key: key.clone(), owner }, 1_000)?;
    same("the claimed owner", &answer.outbox().and_then(engine::effect::OutboxAnswer::owner), &Some(owner))?;
    same("another owner cannot complete", &effects.act(&EffectAct::OutboxComplete { key: key.clone(), owner: other }, 1_001).map(|(change, _answer)| change).is_err(), &true)?;
    let end = deadline(1_000)?;
    let (_row, answer) = effects.act(&EffectAct::OutboxExpire { key: key.clone() }, end)?;
    same("an expired claim is unknown", &answer.outbox().map(engine::effect::OutboxAnswer::state), &Some(OutboxState::Unknown))?;
    let (_row, answer) = effects.act(&EffectAct::OutboxReconcile { key, agent: owner }, end)?;
    same("the reconciled outbox", &answer.outbox().map(engine::effect::OutboxAnswer::state), &Some(OutboxState::Reconciled))?;
    let record = OutboxRecord::enqueued(OperationKey::new(wall, "other")?, 1_000);
    same("a fresh record is pending", &record.state(), &OutboxState::Pending)
}
