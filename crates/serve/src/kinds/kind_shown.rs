//! A kind version in force as the route shows it.

use super::answers::{EffectAnswer, KindAnswer, NodeAnswer, OperationAnswer, ParameterAnswer, TransactionAnswer, ValueAnswer};
use super::expansion_shown::expansion_of;
use super::facts_shown::facts_of;
use super::naming::Naming;
use super::record_shown::record_of;
use super::rules_shown::rules_of;
use super::words::{act_word, class_word, effect_word, type_word};
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Act;
use engine::kind_rules::kinds::HeldKind;
use unit::shelf::Stored as Held;
use unit::transactions::Effect;

impl KindAnswer {
    /// The kind version `held`, carried by the act `transaction` as `carried`.
    ///
    /// # Errors
    /// `CountBeyondRange` (the seal's) for a count a membership kind declares that does not fit 63 bits.
    pub fn of(held: &Held, transaction: Uuid, carried: Act, naming: Naming<'_>) -> Result<Self, Refusal> {
        let mut answer = Self {
            class: held.class().number(),
            class_name: String::from(class_word(held.class())),
            name: String::from(held.name()),
            version: held.version(),
            transaction: transaction.to_string(),
            carried: String::from(act_word(carried)),
            facts: Vec::new(),
            record: None,
            node: None,
            operation: None,
            transaction_kind: None,
        };
        match held {
            Held::Agent(kind) => {
                answer.facts = facts_of(kind.body(), naming);
                answer.record = Some(record_of(kind.body(), kind.body().access(), None));
            }
            Held::Entity(kind) => {
                answer.facts = facts_of(kind.body(), naming);
                answer.record = Some(record_of(kind.body(), kind.body().access(), ValueAnswer::of(kind.body().value())));
            }
            Held::Membership(kind) => {
                answer.facts = facts_of(kind.body(), naming);
                answer.node = Some(NodeAnswer::of(kind.body())?);
            }
            Held::Operation(kind) => {
                answer.facts = facts_of(kind.body(), naming);
                let parameters = kind.body().parameters().map(|(name, fact_type)| ParameterAnswer { name: String::from(name), holds: String::from(type_word(fact_type)) });
                let units = kind.body().unit_parameters().map(|(name, unit_kind)| ParameterAnswer { name: String::from(name), holds: format!("unit of {unit_kind}") });
                answer.operation = Some(OperationAnswer { parameters: parameters.chain(units).collect(), expansion: kind.body().steps().iter().map(expansion_of).collect(), guards: rules_of(kind.body().guards()) });
            }
            Held::Transaction(kind) => {
                answer.facts = facts_of(kind.body(), naming);
                let effects = (1_i64..).map(Effect::from_number).take_while(Result::is_ok).flatten().filter(|effect| kind.body().allows(effect.clone()));
                answer.transaction_kind = Some(TransactionAnswer {
                    atomicity: String::from("whole"),
                    effects: effects.map(|effect| EffectAnswer { number: effect.number(), effect: String::from(effect_word(effect)) }).collect(),
                });
            }
            Held::Trigger(kind) => answer.facts = facts_of(kind.body(), naming),
        }
        Ok(answer)
    }
}
