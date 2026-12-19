//! Adversarial (2026-11-14): a key set proves for one wall, its own (`KeySet::wall`): a claim of another wall is refused against
//! it, and no key row of another wall folds into it.

use base::fact::Facts;
use base::id::{self, Uuid};
use trigger::claim::{Claim, Named};
use trigger::key::{self, KeyEndRow, KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal;

fn origin_key(origin: Uuid, agent: Uuid) -> Result<OriginKey, String> {
    OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32])
        .map_err(|r| format!("{r:?}"))
}

#[test]
fn enforced_a_claim_is_proven_only_for_the_wall_its_keys_prove_for() -> Result<(), String> {
    let (wall, origin, agent) = (id::issue(), id::issue(), id::issue());
    let signing = origin_key(origin, agent)?;
    let claim = |of: Uuid| {
        Claim::new(&signing, |named| match named { Named::Wall => of, Named::Id | Named::Action => id::issue(), Named::Agent => agent }, [1; 32], trigger::claim::Custom::Absent)
            .and_then(|claim| claim.sign(&signing))
    };
    let own = key::KeySet::of(wall, &[KeyRow::new(wall, id::issue(), signing.public(), 0).map_err(|r| format!("{r:?}"))?], &[]).map_err(|r| format!("{r:?}"))?;
    let _proven = claim(wall).and_then(|received| received.verify(&own, 10, Facts::None)).map_err(|r| format!("a claim of the keys' wall: {r:?}"))?;
    let other = id::issue();
    let elsewhere = key::KeySet::of(other, &[KeyRow::new(other, id::issue(), signing.public(), 0).map_err(|r| format!("{r:?}"))?], &[]).map_err(|r| format!("{r:?}"))?;
    match claim(wall).and_then(|received| received.verify(&elsewhere, 10, Facts::None)) {
        Err(Refusal::ClaimOfAnotherWall) => Ok(()),
        other => Err(format!("a claim checked against another wall's keys: want ClaimOfAnotherWall, got {other:?}")),
    }
}

#[test]
fn enforced_no_key_row_of_another_wall_folds_into_a_walls_keys() -> Result<(), String> {
    let (wall, other, tx) = (id::issue(), id::issue(), id::issue());
    let signing = origin_key(id::issue(), id::issue())?;
    let own = KeyRow::new(wall, tx, signing.public(), 0).map_err(|r| format!("a key row at 0: {r:?}"))?;
    let folded = key::KeySet::of(wall, std::slice::from_ref(&own), &[]).map_err(|r| format!("a wall's own row: {r:?}"))?;
    if folded.wall() != wall || !folded.holds(signing.id()) {
        return Err(String::from("a wall's own key row did not fold into its keys"));
    }
    for (what, rows, ends) in [
        ("a key row of another wall", vec![KeyRow::new(other, tx, signing.public(), 0).map_err(|r| format!("a key row at 0: {r:?}"))?], Vec::new()),
        ("an end of another wall", vec![own], vec![KeyEndRow::new(other, tx, signing.id(), 5).map_err(|r| format!("an end at 5: {r:?}"))?]),
    ] {
        match key::KeySet::of(wall, &rows, &ends) {
            Err(Refusal::KeyOfAnotherWall) => {}
            other => return Err(format!("{what}: want KeyOfAnotherWall, got {other:?}")),
        }
    }
    Ok(())
}
