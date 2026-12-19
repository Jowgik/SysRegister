//! The facts a body's action states.

use crate::body::act_fact::ActFactBody;
use crate::body::refusal::Refusal;
use crate::body::whole::Body;
use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::unparsed::Unparsed;
use crate::refusal::Refusal as EngineRefusal;

/// The facts a body's action states, each through its one door (`ActFactBody::ask`), in the order stated: the one translation of
/// them, for the parse and for a reader of a stored act's carried version.
pub(super) fn asked(facts: &[ActFactBody]) -> Result<Vec<ActFact>, EngineRefusal> {
    facts.iter().map(ActFactBody::ask).collect()
}

/// The facts the action of a written trigger's body states, read as the parse reads them (`asked`), with no kind of the wall: an
/// action's facts take no kind, so a reader of the stored act reads them with no parse of the rest (`recorded::Act::carriage`).
///
/// # Errors
/// `NotJson` or `ShapeWrong` for a body that is no body, which the parse refuses whole; the refusal of a fact's id or value.
pub(crate) fn action_facts(written: &Unparsed) -> Result<ActFacts, EngineRefusal> {
    let body: Body = serde_json::from_slice(written.body()).map_err(|error| Refusal::of(&error))?;
    Ok(asked(&body.action_facts)?.into_iter().collect())
}
