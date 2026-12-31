//! Red team (ADR 0004; plan.md step 4; docs/design.md section 7, E1; core-rules.md bar 6). Origin is a signature over the whole
//! command: a proof made for one payload, action, wall or agent must not stand for another, a claim may name only the key's own
//! agent, and a key past its end proves nothing. Each attack is the tampered input beside the good proof it would otherwise be.

use base::fact::Facts;
use base::id::{self, Uuid};
use support::failure::Failure;
use trigger::claim::{Claim, Custom, Named, Received};
use trigger::key::{self, KeyEndRow, KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal;

/// The origin's signing key, its id, its origin and the one agent it may prove for.
fn origin_key(origin: Uuid, agent: Uuid) -> Result<OriginKey, Refusal> {
    OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32])
}

/// A signed claim of `wall`, naming `agent`, over `payload`, with fresh ids for the act's id and action.
fn signed(keys: &OriginKey, wall: Uuid, agent: Uuid, payload: [u8; 32]) -> Result<Received, Refusal> {
    let claim = Claim::new(keys, |named| match named {
        Named::Wall => wall,
        Named::Id | Named::Action => id::issue(),
        Named::Agent => agent,
    }, payload, Custom::Absent)?;
    claim.sign(keys)
}

#[test]
fn redteam_a_proof_of_one_payload_or_action_or_wall_stands_for_no_other() -> Result<(), Failure> {
    let (wall, origin, agent) = (id::issue(), id::issue(), id::issue());
    let keys = origin_key(origin, agent)?;
    let at = signed(&keys, wall, agent, [1; 32])?;
    let set = key::KeySet::of(wall, &[KeyRow::new(wall, id::issue(), keys.public(), 0)?], &[])?;
    let claim = at.claim().clone();
    let proof_key = at.proof().key();
    let proof = *at.proof().signature();
    let from = |named: Named| match named {
        Named::Wall => claim.wall(),
        Named::Id => claim.id(),
        Named::Agent => claim.agent(),
        Named::Action => claim.action(),
    };
    // The good proof, for the record.
    if let Err(refused) = at.verify(&set, 10, Facts::None) {
        return Err(Failure::from(refused).within("the proof the key made for its own claim"));
    }
    // The same proof under a payload the origin never signed.
    let wrong_payload = Received::restored(origin, from, [2; 32], Custom::Absent, proof_key, &proof)?;
    match wrong_payload.verify(&set, 10, Facts::None) {
        Err(Refusal::ProofDoesNotMatch) => {}
        other => return Err(Failure::unrefused(&Refusal::ProofDoesNotMatch, &other).within("a proof over one payload verified over another")),
    }
    // The same proof naming another action.
    let wrong_action = Received::restored(origin, |named| match named {
        Named::Wall => claim.wall(),
        Named::Id => claim.id(),
        Named::Agent => claim.agent(),
        Named::Action => id::issue(),
    }, claim.payload(), Custom::Absent, proof_key, &proof)?;
    match wrong_action.verify(&set, 10, Facts::None) {
        Err(Refusal::ProofDoesNotMatch) => {}
        other => return Err(Failure::unrefused(&Refusal::ProofDoesNotMatch, &other).within("a proof over one action verified over another")),
    }
    // The same proof naming another wall.
    let wrong_wall = Received::restored(origin, |named| match named {
        Named::Wall => id::issue(),
        Named::Id => claim.id(),
        Named::Agent => claim.agent(),
        Named::Action => claim.action(),
    }, claim.payload(), Custom::Absent, proof_key, &proof)?;
    match wrong_wall.verify(&set, 10, Facts::None) {
        Err(Refusal::ProofDoesNotMatch) => {}
        other => return Err(Failure::unrefused(&Refusal::ProofDoesNotMatch, &other).within("a proof over one wall verified over another")),
    }
    Ok(())
}

#[test]
fn redteam_a_claim_may_name_only_the_agent_of_the_key_that_signed_it() -> Result<(), Failure> {
    let (wall, origin, agent) = (id::issue(), id::issue(), id::issue());
    let keys = origin_key(origin, agent)?;
    let set = key::KeySet::of(wall, &[KeyRow::new(wall, id::issue(), keys.public(), 0)?], &[])?;
    let stranger = signed(&keys, wall, id::issue(), [4; 32])?;
    match stranger.verify(&set, 10, Facts::None) {
        Err(Refusal::AgentOfAnotherKey) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::AgentOfAnotherKey, &other).within("a claim naming another agent than its key's")),
    }
}

#[test]
fn redteam_a_key_proves_nothing_at_or_after_its_end_and_proves_before_it() -> Result<(), Failure> {
    let (wall, origin, agent, tx) = (id::issue(), id::issue(), id::issue(), id::issue());
    let keys = origin_key(origin, agent)?;
    let set = key::KeySet::of(
        wall,
        &[KeyRow::new(wall, tx, keys.public(), 0)?],
        &[KeyEndRow::new(wall, tx, keys.id(), 5)?],
    )?;
    if let Err(refused) = signed(&keys, wall, agent, [5; 32])?.verify(&set, 4, Facts::None) {
        return Err(Failure::from(refused).within("a claim one unit of time before its key's end"));
    }
    match signed(&keys, wall, agent, [6; 32])?.verify(&set, 5, Facts::None) {
        Err(Refusal::KeyEnded) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::KeyEnded, &other).within("a key at its end")),
    }
}
