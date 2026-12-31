//! Reads the facts an act states as a kind version.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::attributes::{ACT, BODY, CLASS, NAME, PROJECT, RESTORES, VERSION};
use crate::kind_rules::carried::source::Restores;
use crate::kind_rules::kinds::{Held, HeldKind};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// The facts an act states, keyed by attribute: each of the eight is read by its key and never searched for. The second value is
/// whether an attribute is stated twice, which every caller refuses `BodyMalformed`: `stored` and `traced` at once; `read` after
/// the class and every body's type, so a body stated as another type is still its declaration's `ValueTypeMismatch`.
pub(in crate::kind_rules) fn keyed<'f>(facts: impl Iterator<Item = (Uuid, &'f FactValue)>) -> (BTreeMap<Uuid, &'f FactValue>, bool) {
    let mut keyed = BTreeMap::new();
    let mut repeated = false;
    for (attribute, value) in facts {
        if keyed.insert(attribute, value).is_some() {
            repeated = true;
        }
    }
    (keyed, repeated)
}

/// The value stated under `attribute`.
///
/// # Errors
/// `BodyMalformed` when none is stated.
pub(in crate::kind_rules) fn given<'f>(facts: &BTreeMap<Uuid, &'f FactValue>, attribute: Uuid) -> Result<&'f FactValue, Rule> {
    facts.get(&attribute).copied().ok_or(Rule::BodyMalformed)
}

/// The earlier version the facts say the carried one restores.
///
/// # Errors
/// `BodyMalformed` for a value that is no number.
pub(super) fn restores_of(facts: &BTreeMap<Uuid, &FactValue>) -> Result<Restores, Rule> {
    match facts.get(&RESTORES) {
        Some(stated) => Ok(Restores::Version(stated.number_or(Rule::BodyMalformed)?)),
        None => Ok(Restores::Nothing),
    }
}

/// The act the facts state, the project and the kind version, read before any declaration is asked.
///
/// # Errors
/// `BodyMalformed` for a missing value or one of the wrong type, or an act number no act has; the refusal of the id's parser, or of
/// `Held::stored` for the class, the version or the body, whole. A trigger kind is carried as every other class is (founder,
/// 2026-12-15: "Trigger: A"; design.md 4.7): `TriggerKindCarried` (JG1296) is no longer raised.
pub(super) fn version_of(facts: &BTreeMap<Uuid, &FactValue>) -> Result<(Act, Uuid, Held), Rule> {
    let act = Act::stated(given(facts, ACT)?)?;
    let text = |attribute: Uuid| given(facts, attribute)?.text_or(Rule::BodyMalformed);
    let number = |attribute: Uuid| given(facts, attribute)?.number_or(Rule::BodyMalformed);
    let bytes = |attribute: Uuid| given(facts, attribute)?.bytes_or(Rule::BodyMalformed);
    // The class and the body are read before the project: a class no crate names is refused `ClassUnknown` (JG1201) before any other
    // value of the carried facts is parsed, and a body of another class is that class's own refusal before the project's bytes.
    let held = Held::stored(number(CLASS)?, text(NAME)?, number(VERSION)?, bytes(BODY)?)?;
    let project_bytes = <[u8; 16]>::try_from(bytes(PROJECT)?).map_err(|_not_sixteen| Rule::from(base::refusal::Refusal::StoredIdNotSixteenBytes))?;
    let project = base::id::from_bytes(project_bytes).map_err(Rule::from)?;
    Ok((act, project, held))
}
