//! A kind's facts as the route shows them.

use super::answers::{KindFactAnswer, LimitsAnswer};
use super::naming::Naming;
use super::words::type_word;
use contract::names::name_of;
use unit::records::{Describes, Sensitivity};

/// The facts a kind describes, each with its mark, its name, its type and its limits, in the order of their attributes.
pub(super) fn facts_of(kind: &impl Describes, naming: Naming<'_>) -> Vec<KindFactAnswer> {
    kind.described()
        .iter()
        .map(|(attribute, mark)| {
            let declaration = naming.declared.get(attribute);
            KindFactAnswer {
                attribute: attribute.to_string(),
                name: name_of(naming.labels, *attribute).map(String::from),
                r#type: declaration.map(|held| String::from(type_word(held.limits().fact_type()))),
                limits: declaration.map(|held| LimitsAnswer::of(held.limits())),
                sensitive: match mark {
                    Sensitivity::Sensitive => true,
                    Sensitivity::NotSensitive => false,
                },
            }
        })
        .collect()
}
