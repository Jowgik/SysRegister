//! A kind's facts as the route shows them.

use super::answers::{KindFactAnswer, LimitsAnswer};
use super::naming::Naming;
use super::words::type_word;
use base::fact::Need;
use base::id::Uuid;
use contract::names::name_of;
use std::collections::BTreeMap;
use unit::records::{Describes, Sensitivity};

/// The facts a kind describes, each with its mark, its name, its type, its limits, whether a start must state it and how it is unique, in
/// the order of their attributes.
pub(super) fn facts_of(kind: &impl Describes, naming: &Naming<'_>, unique: &BTreeMap<Uuid, String>) -> Vec<KindFactAnswer> {
    kind.described()
        .iter()
        .map(|(attribute, mark)| {
            let declaration = naming.declared.get(attribute);
            KindFactAnswer {
                attribute: attribute.to_string(),
                name: name_of(naming.labels, *attribute).map(String::from),
                r#type: declaration.map(|held| String::from(type_word(&held.limits().fact_type()))),
                limits: declaration.map(|held| LimitsAnswer::of(held.limits())),
                required: declaration.map(|held| matches!(held.need(), Need::Required)),
                unique: unique.get(attribute).cloned(),
                sensitive: match mark {
                    Sensitivity::Sensitive => true,
                    Sensitivity::NotSensitive => false,
                },
            }
        })
        .collect()
}
