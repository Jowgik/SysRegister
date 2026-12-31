//! A kind version in force as the route shows it.

use super::answers::{EffectAnswer, KindAnswer, KindEndAnswer, NodeAnswer, OperationAnswer, ParameterAnswer, TransactionAnswer, ValueAnswer};
use super::expansion_shown::expansion_of;
use super::facts_shown::facts_of;
use super::naming::Naming;
use super::record_shown::record_of;
use super::rules_shown::rules_of;
use super::words::{act_word, class_word, comparison_word, effect_word, type_word};
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Act;
use engine::kind_rules::kinds::{HeldKind, Life};
use std::collections::BTreeMap;
use unit::operations::{Parameter, ParameterType};
use unit::records::Stateful;
use unit::shelf::Stored as Held;
use unit::transactions::Effect;

/// What an optional parameter or a list's field holds: a fact's type, or unit of and the name of its kind.
fn typed_word(typed: &ParameterType) -> String {
    match typed {
        ParameterType::Fact(fact_type) => String::from(type_word(fact_type)),
        ParameterType::Unit(kind) => format!("unit of {kind}"),
    }
}

/// The unique comparison of each fact of a record-like kind, by attribute.
fn unique_of<B: Stateful>(body: &B) -> BTreeMap<Uuid, String> {
    body.unique_attributes()
        .filter_map(|attribute| body.unique_comparison(attribute).map(|comparison| (attribute, String::from(comparison_word(&comparison)))))
        .collect()
}

/// The unique comparison of each fact of `held`, by attribute: none for a kind that declares no fact unique.
fn uniques(held: &Held) -> BTreeMap<Uuid, String> {
    match held {
        Held::Entity(kind) => unique_of(kind.body()),
        Held::Agent(kind) => unique_of(kind.body()),
        Held::Membership(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => BTreeMap::new(),
    }
}

/// One parameter of an operation in the definitions file's form, in the order the kind holds its parameters.
fn parameter_shown(name: &str, parameter: &Parameter) -> ParameterAnswer {
    let holds = match parameter {
        Parameter::Required(ParameterType::Fact(fact_type)) => String::from(type_word(fact_type)),
        Parameter::Required(ParameterType::Unit(kind)) => format!("unit of {kind}"),
        Parameter::Optional(typed) => format!("optional {}", typed_word(typed)),
        Parameter::List(fields) => {
            let fields: Vec<String> = fields.iter().map(|(field, typed)| format!("{field}: {}", typed_word(typed))).collect();
            format!("list of {}", fields.join(", "))
        }
    };
    ParameterAnswer { name: String::from(name), holds }
}

impl KindEndAnswer {
    /// The end of the kind named `kind`, which stands at `life`; none for a kind in force with no end.
    #[must_use]
    pub fn of(kind: &str, life: &Life) -> Option<Self> {
        let (life, ends) = match life {
            Life::InForce => return None,
            Life::Deprecated { ends } => ("deprecated", *ends),
            Life::Retired { at } => ("retired", *at),
        };
        Some(Self { kind: String::from(kind), life: String::from(life), ends })
    }
}

impl KindAnswer {
    /// The kind version `held`, carried by the act `transaction` as `carried`, its kind standing at `life`.
    ///
    /// # Errors
    /// `CountBeyondRange` (the seal's) for a count a membership kind declares that does not fit 63 bits.
    pub fn of(held: &Held, transaction: Uuid, carried: &Act, naming: &Naming<'_>, life: &Life) -> Result<Self, Refusal> {
        let mut answer = Self {
            class: held.class().number(),
            class_name: String::from(class_word(&held.class())),
            name: String::from(held.name()),
            version: held.version(),
            transaction: transaction.to_string(),
            carried: String::from(act_word(carried)),
            facts: Vec::new(),
            record: None,
            node: None,
            operation: None,
            transaction_kind: None,
            end: KindEndAnswer::of(held.name(), life),
        };
        let unique = uniques(held);
        match held {
            Held::Agent(kind) => {
                answer.facts = facts_of(kind.body(), naming, &unique);
                answer.record = Some(record_of(kind.body(), &kind.body().access(), None, naming));
            }
            Held::Entity(kind) => {
                answer.facts = facts_of(kind.body(), naming, &unique);
                answer.record = Some(record_of(kind.body(), &kind.body().access(), ValueAnswer::of(kind.body().value()), naming));
            }
            Held::Membership(kind) => {
                answer.facts = facts_of(kind.body(), naming, &unique);
                answer.node = Some(NodeAnswer::of(kind.body(), naming)?);
            }
            Held::Operation(kind) => {
                answer.facts = facts_of(kind.body(), naming, &unique);
                let parameters = kind.body().typed().iter().map(|(name, parameter)| parameter_shown(name, parameter)).collect();
                let expansion = kind.body().steps().iter().map(|step| expansion_of(step, naming)).collect();
                answer.operation = Some(OperationAnswer { parameters, expansion, guards: rules_of(kind.body().guards(), naming) });
            }
            Held::Transaction(kind) => {
                answer.facts = facts_of(kind.body(), naming, &unique);
                let effects = (1_i64..).map(Effect::from_number).take_while(Result::is_ok).flatten().filter(|effect| kind.body().allows(effect));
                answer.transaction_kind = Some(TransactionAnswer {
                    atomicity: String::from("whole"),
                    effects: effects.map(|effect| EffectAnswer { number: effect.number(), effect: String::from(effect_word(&effect)) }).collect(),
                });
            }
            Held::Trigger(kind) => answer.facts = facts_of(kind.body(), naming, &unique),
        }
        Ok(answer)
    }
}
