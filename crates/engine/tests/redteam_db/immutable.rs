//! Immutability and enforcement of what a wall declares (promises 1 and 6; design.md section 1: "the record is connected, immutable";
//! section 7, E1: "signed triggers; the store holds public keys only"). A declaration is sealed by its act and never edited: its end is
//! a later row. A developer with every grant tries to make a declaration say another thing by the doors a declaration has: ending it
//! and declaring it again, and a key row begun under the id of the key that signs. Each stands beside its good case.

use crate::rig::{Rig, refusal_code, run};
use base::id;
use support::failure::Failure;
use trigger::key::{KeyNamed, OriginKey};

#[test]
fn immutable_a_key_cannot_be_begun_under_the_id_of_the_key_that_signs_and_the_wall_goes_on() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let clash = OriginKey::new(|named| match named { KeyNamed::Origin => wall.origin, KeyNamed::Id => wall.key_id, KeyNamed::Agent => wall.agent }, &[0x5A_u8; 32])?;
        let attack = wall.writer.apply(wall.command("begins a key under the id of the one that signs")?.beginning_key(clash.public())).await;
        let code = refusal_code(&attack, "WON: a second key was begun under the id of the key the wall's agent signs with")?;
        support::say!("a key begun under a used key id: {code}");
        if code != "JG406" {
            return Err(Failure::unequal("the refusal's code of a key begun under a used key id (KeyIdAmbiguous)", "JG406", code));
        }
        wall.does(wall.command("an act signed by the first key goes on")?.starting(rig.stock("after", 1)?), "the wall acts after the attack").await?;
        let fresh = OriginKey::new(|named| match named { KeyNamed::Origin => wall.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => wall.agent }, &[0x5A_u8; 32])?;
        wall.does(wall.command("begins a key under a new id")?.beginning_key(fresh.public()), "the good case: a key under a new id").await?;
        rig.audit(wall).await
    })
}
