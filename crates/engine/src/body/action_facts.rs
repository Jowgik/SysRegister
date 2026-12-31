//! The facts a body's action states.

use crate::body::act_fact::ActFactBody;
use crate::body::declare::DeclareBody;
use crate::body::kind_declared::KindDeclaredBody;
use crate::body::kind_end::KindEndBody;
use crate::body::refusal::Refusal;
use crate::body::whole::Body;
use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::unparsed::Unparsed;
use crate::declaration::fact::FactDeclaration;
use crate::kind_rules::carried::Carried;
use crate::refusal::Refusal as EngineRefusal;
use base::id::Uuid;

/// What a written body says of the updates of a wall's kinds its act makes.
#[derive(Debug, Clone)]
pub struct Updating {
    /// The facts its action states.
    pub(crate) facts: ActFacts,
    /// How many units and nodes it changes.
    pub(crate) changes: usize,
    /// The reason it is signed with.
    pub(crate) reason: String,
}

/// The facts a body's action states, each through its one door (`ActFactBody::ask`), in the order stated: the one translation of
/// them, for the parse and for a reader of a stored act's carried version.
pub(super) fn asked(facts: &[ActFactBody]) -> Result<Vec<ActFact>, EngineRefusal> {
    facts.iter().map(ActFactBody::ask).collect()
}

/// The facts that carry each kind version of `kinds_declared` on `wall`, read against `standing`, the facts declared beside it, and those of
/// the step `kind_end` of a kind's end: the facts the engine states for the body, for the parse and for a reader of a stored act alike.
///
/// # Errors
/// The refusal of a kind version, with its own code; the abstract unit's of a step's name or time.
pub(super) fn updated(kinds_declared: &[KindDeclaredBody], kind_end: Option<&KindEndBody>, standing: &[FactDeclaration], wall: Uuid) -> Result<Vec<ActFact>, EngineRefusal> {
    let mut facts = Vec::new();
    for kind in kinds_declared {
        facts.extend(Carried::declared_stored(wall, kind.class, &kind.name, kind.version, &kind.body, standing).map_err(EngineRefusal::Carry)?.facts()?);
    }
    if let Some(step) = kind_end {
        facts.extend(step.end().facts()?);
    }
    Ok(facts)
}

/// What the body of a written trigger says of the updates its act makes, its action's facts read as the parse reads them (`asked`,
/// `updated`), with no kind of the wall: an action's facts take no kind, so a reader of the stored act reads them with no parse of the rest
/// (`recorded::Act::carriage`, `kind_rules::updates`).
///
/// # Errors
/// `NotJson` or `ShapeWrong` for a body that is no body, which the parse refuses whole; the refusal of a fact's id or value, of a
/// declaration, or of `updated`.
pub(crate) fn updating(written: &Unparsed) -> Result<Updating, EngineRefusal> {
    let body: Body = serde_json::from_slice(written.body()).map_err(|error| Refusal::of(&error))?;
    let mut standing = Vec::new();
    for each in &body.declarations {
        match each {
            DeclareBody::Fact(fact) => standing.push(fact.declaration()?),
            DeclareBody::Measure(_measure) => {}
        }
    }
    let mut facts = asked(&body.action_facts)?;
    facts.extend(updated(&body.kinds_declared, body.kind_end.as_ref(), &standing, written.received().claim().wall())?);
    Ok(Updating { facts: facts.into_iter().collect(), changes: body.changes.len(), reason: body.reason })
}
