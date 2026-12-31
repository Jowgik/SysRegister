//! Reads the version an action's facts carry, held to the wall's declarations.

use crate::cause::Cause;
use crate::command::ActFacts;
use crate::declaration::Terms;
use crate::declaration::fact::{FactDeclaration, StatedLimits};
use crate::kind_rules::carried::attributes::{ACT, BODY, CLASS, DECLARING};
use crate::kind_rules::carried::source::Source;
use crate::kind_rules::carried::stated::{given, keyed};
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::kinds::HeldKind;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use super::{restores_of, version_of};
use unit::shelf::Class;

/// The refusal of a body a carried version's class does not read, as the carried read gives it: the codec's `BodyMalformed`
/// (JG219) passed up in `Unit`, the nested `Unit` the design names for a body under another class, in place of the kind unit's
/// own `BodyMalformed` (JG1200) or `AccessUnknown` (JG1268) that the class's read gives for the same bytes. The class's own
/// reading of the body as a body is unread bytes, whatever field it trips on first; a body that reads and then breaks a rule of
/// its class is that rule's refusal (`DesignInconsistent`, `Unsatisfiable`), left as it is.
fn body_read(rule: Rule) -> Rule {
    if let Rule::Unit(unit::refusal::Refusal::BodyMalformed | unit::refusal::Refusal::AccessUnknown) = rule {
        Rule::Unit(unit::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed))
    } else {
        rule
    }
}

impl Carried {
    /// The version an action's facts carry, held to the wall's declarations: `None` when the action states no act number;
    /// refused when it states it and not all of the rest, states one of the wrong type or twice, or names an attribute no declaration
    /// stands for (JG056). The act that carries the version declares `own` too (a founding act declares the attributes its agent kind
    /// names; a project's declaring act declares beside its kinds), so those stand for it; `terms` is asked for the other attributes
    /// only (`Memory::terms`), so the wall's declarations are the one source and no attribute is taken from the version.
    ///
    /// # Errors
    /// As above, and the refusals of `terms` and of `Source::of`.
    pub fn read(facts: &ActFacts, own: &[Uuid], terms: impl Fn(&[Uuid]) -> Result<Terms, Cause>) -> Result<Option<Carried>, Cause> {
        if facts == &ActFacts::Unstated || !facts.states(ACT) {
            return Ok(None);
        }
        // The class is checked before any other value is parsed: a class no crate names is `ClassUnknown` (JG1201) whatever type
        // the act states the other carried facts in. The body's type is held to its declaration next, so a body of another type is
        // that declaration's `ValueTypeMismatch`; only then is the body parsed by its class, before the project's bytes (`version_of`).
        let (stated, repeated) = keyed(facts.stated().map(|fact| (fact.attribute(), fact.value())));
        let class = given(&stated, CLASS).map_err(Cause::Kind)?.number_or(Rule::BodyMalformed).map_err(Cause::Kind)?;
        let _class = Class::from_number(class).map_err(|refusal| Cause::Kind(Rule::Unit(refusal)))?;
        // The body is held to the engine's own declaration of it before it is parsed: a body stated as another type is that
        // declaration's `ValueTypeMismatch` (JG060), before `version_of` reads it as bytes. The declaration is the engine's
        // (`Carried::built_in`), so this check takes no term of the wall, which a read of a stored act's facts does not carry.
        // Every stated body is checked, and a repeated attribute is refused only after them, so a body stated as another type is
        // still the declaration's `ValueTypeMismatch` and not the key's `BodyMalformed`.
        let body_most = i64::try_from(base::blob::LIMIT).map_err(|_too_large| Cause::of_declaration(crate::declaration::refusal::FactRefusal::LimitOutOfType))?;
        let body = FactDeclaration::of(BODY, &StatedLimits::bytes(1, body_most)).map_err(Cause::of_declaration)?;
        for fact in facts.stated().filter(|fact| fact.attribute() == BODY) {
            let _checked = body.check(fact.value()).map_err(Cause::of_declaration)?;
        }
        if repeated {
            return Err(Cause::Kind(Rule::BodyMalformed));
        }
        let (act, project, held) = version_of(&stated).map_err(|rule| Cause::Kind(body_read(rule)))?;
        let named: Vec<Uuid> = held.named_attributes().into_iter().filter(|attribute| !own.contains(attribute)).collect();
        let standing = terms(&named)?;
        Self::covered(&held, own, standing.declarations().map(FactDeclaration::attribute))?;
        let restores = restores_of(&stated).map_err(Cause::Kind)?;
        let (source, declaring) = Source::of(act, stated.get(&DECLARING).copied(), &restores).map_err(Cause::Kind)?;
        Ok(Some(Self { source, declaring, project, held }))
    }
}
