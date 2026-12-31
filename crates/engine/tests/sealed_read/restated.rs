//! A change that states a sensitive value the unit already holds changes nothing (rule 1, JG512): the incoming plain value is compared
//! with the value the unit holds opened, never with the sealed bytes its row holds.

use crate::common::{applied, run};
use crate::scene::{Scene, text};
use engine::outcome::Outcome;
use support::failure::Failure;

#[test]
fn stating_the_sensitive_value_a_unit_holds_again_is_a_restatement() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, _first) = scene.started("fine").await?;
        match scene.send(scene.states(note, text(scene.secret, "fine")?)?).await {
            Ok(Outcome::Refused(refused)) if refused.cause().code() == "JG512" => {}
            other => return Err(Failure::unequal("the code of a restatement, the same secret stated again", "JG512", &other)),
        }
        let _changed = applied(scene.send(scene.states(note, text(scene.secret, "second words")?)?).await, "another secret is a change")?;
        Ok(())
    })
}
