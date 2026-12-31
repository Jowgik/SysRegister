//! A refused act's command row holds its sensitive values sealed under the keys of the facts it tried to state: a signed erasure
//! act naming the refused unit and fact destroys that key, though no fact row was written (design.md section 10; ADR 0012; row 119).

use crate::common::{applied, run};
use crate::scene::Scene;
use action::operation::Operation;
use engine::outcome::Outcome;
use support::failure::Failure;

#[test]
fn private_a_refused_acts_command_copy_is_destroyed_by_a_signed_erasure_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let forbidden = scene.starting("forbidden")?;
        let unit = forbidden.unit();
        match scene.send(scene.starts(&forbidden)?).await {
            Ok(Outcome::Refused(_)) => {}
            other => return Err(Failure::unequal("the forbidden start", "a recorded refusal", &other)),
        }
        let before = scene.lane.keys.owned(scene.writer.wall(), unit, scene.secret).await?;
        if before.is_empty() {
            return Err(Failure::unequal("keys of the refused act before its erasure", "at least one", &before));
        }
        let body = crate::bodies::erasure_body(unit, &[scene.secret])?;
        let _erased = applied(scene.writer.apply(crate::bodies::signed(&scene.world, &body, &Operation::Erase)?).await, "the erasure body asks")?;
        let after = scene.lane.keys.owned(scene.writer.wall(), unit, scene.secret).await?;
        if after.is_empty() {
            Ok(())
        } else {
            Err(Failure::unequal("keys of the refused act after its erasure", "none", &after))
        }
    })
}
