//! A rule whose operand is a sensitive fact is judged with the opened value (the scene's rule: `secret != "forbidden"`): on a start,
//! on a change that states the fact (the act's own plain value, judged before it is sealed) and on a change that only reads what the
//! unit holds (the stored value, opened).

use crate::common::{applied, run};
use crate::scene::{Scene, text};
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use fixture::outcome::denied;
use support::failure::Failure;

/// The cause of the rule `secret != "forbidden"` when it does not hold.
fn must_differ() -> Cause {
    Cause::Kind(Rule::Unit(unit::refusal::Refusal::Operator(operators::refusal::Refusal::MustDiffer)))
}

#[test]
fn a_rule_over_a_sensitive_fact_is_judged_on_start() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let forbidden = scene.starting("forbidden")?;
        denied(scene.send(scene.starts(&forbidden)?).await, &must_differ(), "a start whose own secret breaks the rule")?;
        let _fine = scene.started("fine").await?;
        Ok(())
    })
}

#[test]
fn a_rule_over_a_sensitive_fact_is_judged_on_a_change() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, _first) = scene.started("fine").await?;
        // The act's own value is judged as the plain value it states, before it is sealed.
        denied(scene.send(scene.states(note, text(scene.secret, "forbidden")?)?).await, &must_differ(), "a change that states a forbidden secret")?;
        // An act that only closes the note is judged with the secret the note holds, opened (before the opening path: JG1326).
        let _closed = applied(scene.send(scene.states(note, text(scene.state, "closed")?)?).await, "closing a note whose held secret is fine")?;
        // A change that states a new secret is applied.
        let _stated = applied(scene.send(scene.states(note, text(scene.secret, "second words")?)?).await, "a change that states another secret")?;
        Ok(())
    })
}
