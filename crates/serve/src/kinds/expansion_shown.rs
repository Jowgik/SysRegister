//! One step of an operation kind's expansion as words and in the definitions file's form.

use super::answers::ExpansionAnswer;
use super::naming::Naming;
use base::id::Uuid;
use contract::names::name_of;
use serde_json::{Value, json};
use unit::operations::{Action, Bound, Nested, NodeName, Once, Step};

/// A fact and the parameter that gives it, in the definitions file's form.
fn facts_form(facts: &[(Uuid, String)], naming: &Naming<'_>) -> Vec<Value> {
    facts
        .iter()
        .map(|(attribute, parameter)| {
            let fact = match name_of(naming.labels, *attribute) {
                Some(name) => String::from(name),
                None => attribute.to_string(),
            };
            json!({"fact": fact, "parameter": parameter})
        })
        .collect()
}

/// The first member and the others of a join, in the definitions file's form.
fn join_form(members: &[String]) -> (Value, Value) {
    match members.split_first() {
        Some((first, others)) => (Value::String(first.clone()), json!(others)),
        None => (Value::Null, json!([])),
    }
}

/// A step of an operation kind's expansion as words and in the file's form.
pub(super) fn expansion_of(step: &Step, naming: &Naming<'_>) -> ExpansionAnswer {
    match step {
        Step::Once(once) => {
            let (word, says, fields) = once_said(once, naming);
            ExpansionAnswer { step: word, says, fields }
        }
        Step::Each { list, steps } => {
            let inner: Vec<Value> = steps
                .iter()
                .map(|once| {
                    let (word, says, fields) = once_said(once, naming);
                    json!({"step": word, "says": says, "fields": fields})
                })
                .collect();
            let says: Vec<String> = steps
                .iter()
                .map(|once| {
                    let (word, says, _fields) = once_said(once, naming);
                    format!("{word}: {says}")
                })
                .collect();
            ExpansionAnswer { step: String::from("each"), says: format!("once for each item of the list {list:?}: {}", says.join("; ")), fields: json!({"list": list, "steps": inner}) }
        }
    }
}

/// A step that runs at most once, its word, what it does and its fields.
fn once_said(once: &Once, naming: &Naming<'_>) -> (String, String, Value) {
    match once {
        Once::Always(action) => action_said(action, naming),
        Once::When { parameter, action } => {
            let (word, says, fields) = action_said(action, naming);
            (String::from("when"), format!("only when the parameter {parameter:?} is given: {word}: {says}"), json!({"parameter": parameter, "step": word, "fields": fields}))
        }
    }
}

/// What a step does, by its word, its words and its fields.
fn action_said(action: &Action, naming: &Naming<'_>) -> (String, String, Value) {
    match action {
        Action::Primitive(bound) => primitive_said(bound, naming),
        Action::Call(nested) => (String::from("call"), format!("call {}", nested_said(nested)), nested_form(nested)),
    }
}

/// A call of another operation kind, its fields in the engine's form.
fn nested_form(nested: &Nested) -> Value {
    json!({"operation": nested.operation(), "arguments": nested.arguments()})
}

/// A call of another operation kind, each of its parameters with what it is read from.
fn nested_said(nested: &Nested) -> String {
    let arguments: Vec<String> = nested.arguments().iter().map(|(parameter, source)| format!("its parameter {parameter} is {source}")).collect();
    format!("calls the operation {:?}: {}", nested.operation(), arguments.join(", "))
}

/// A unit primitive, by its word, its words and its fields.
fn primitive_said(bound: &Bound, naming: &Naming<'_>) -> (String, String, Value) {
    let facts: Vec<String> = bound.facts().iter().map(|(attribute, parameter)| format!("fact {attribute} is the parameter {parameter}")).collect();
    let says_facts = facts.join(", ");
    match bound {
        Bound::Start { unit, kind, facts: stated } => (String::from("start"), format!("makes the unit {unit:?} of the kind {kind:?} stating {says_facts}"), json!({"unit": unit, "kind": kind, "facts": facts_form(stated, naming)})),
        Bound::Join { node, kind, members, facts: stated } => {
            let (word, says_node) = match node {
                NodeName::Unnamed => ("join", String::from("a node")),
                NodeName::Named(name) => ("join_named", format!("the node {name:?}")),
            };
            let (first, others) = join_form(members);
            let fields = match node {
                NodeName::Unnamed => json!({"kind": kind, "first": first, "others": others, "facts": facts_form(stated, naming)}),
                NodeName::Named(node) => json!({"node": node, "kind": kind, "first": first, "others": others, "facts": facts_form(stated, naming)}),
            };
            (String::from(word), format!("begins {says_node} of the kind {kind:?} with the members {members:?} stating {says_facts}"), fields)
        }
        Bound::JoinInto { node, members } => {
            let (first, others) = join_form(members);
            (String::from("join_into"), format!("joins the units {members:?} into the node the parameter {node:?} hands in"), json!({"node": node, "first": first, "others": others}))
        }
        Bound::Path { measure, amount, from, to } => (
            String::from("transfer"),
            format!("moves the amount parameter {amount:?} of the measure {measure} from the unit {from:?} to the unit {to:?}"),
            json!({"from": from, "to": to, "currency": measure.to_string(), "amount": amount}),
        ),
        Bound::State { unit, facts: stated } => (String::from("state"), format!("states of the unit {unit:?}: {says_facts}"), json!({"unit": unit, "facts": facts_form(stated, naming)})),
        Bound::Retract { unit, facts: stated } => (String::from("retract"), format!("takes back of the unit {unit:?}: {says_facts}"), json!({"unit": unit, "facts": facts_form(stated, naming)})),
        Bound::Leave { unit, node } => (String::from("leave"), format!("makes the unit {unit:?} leave the node {node:?}"), json!({"unit": unit, "node": node})),
    }
}

#[cfg(test)]
mod tests {
    use super::expansion_of;
    use crate::kinds::naming::Naming;
    use base::id;
    use serde_json::json;
    use std::collections::BTreeMap;
    use support::failure::Failure;
    use unit::operations::{Bound, Step};

    #[test]
    fn correct_a_transfer_step_reads_its_file_name_and_fields() -> Result<(), Failure> {
        let measure = id::issue();
        let bound = match Bound::path(measure, "amount", "from", "to") {
            Ok(bound) => bound,
            Err(refused) => return Err(Failure::missing("a path step", &refused)),
        };
        let step = Step::from(bound);
        let (declared, labels) = (BTreeMap::new(), BTreeMap::new());
        let shown = expansion_of(&step, &Naming::of(&declared, &labels));
        let fields = json!({"from": "from", "to": "to", "currency": measure.to_string(), "amount": "amount"});
        if shown.step == "transfer" && shown.fields == fields { Ok(()) } else { Err(Failure::unequal("a transfer step's name and fields", &fields, &shown)) }
    }
}
