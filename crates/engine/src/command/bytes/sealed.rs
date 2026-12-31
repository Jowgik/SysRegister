//! The sealing of a command's personal values as it is stored.

use crate::command::bytes::marks::Marks;
use crate::command::bytes::numbering::Numbering;
use crate::command::bytes::slot::Slot;
use crate::command::changing::Changed;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::command::written::Written;
use crate::grant::Personal;
use crate::keys::{Sealed, WrapKey};
use crate::refusal::Refusal;
use base::codec::{Part, Put};
use base::fact::FactValue;
use node::fact::Ask;
use unit::operations::Source;

/// The JSON array at `key` of `value`, or the body shape refusal when it is absent or not an array.
///
/// # Errors
/// `Body(ShapeWrong)` when the stored body lacks the array.
fn body_array<'a>(value: &'a mut serde_json::Value, key: &str) -> Result<&'a mut Vec<serde_json::Value>, Refusal> {
    value.get_mut(key).and_then(serde_json::Value::as_array_mut).ok_or(Refusal::Body(crate::body::refusal::Refusal::ShapeWrong))
}

/// Put sealed bytes as the body's value: `{"type":"bytes","value":[...]}` in the place of the stored fact's value.
///
/// # Errors
/// `Body(ShapeWrong)` when the object holds no value field.
fn put_sealed_json(object: &mut serde_json::Value, value: &Sealed) -> Result<(), Refusal> {
    let slot = object.get_mut("value").ok_or(Refusal::Body(crate::body::refusal::Refusal::ShapeWrong))?;
    let mut sealed = serde_json::Map::new();
    let _kind = sealed.insert(String::from("type"), serde_json::Value::String(String::from("bytes")));
    let numbers = value.bytes().iter().map(|byte| serde_json::Value::Number(u64::from(*byte).into())).collect();
    let _data = sealed.insert(String::from("value"), serde_json::Value::Array(numbers));
    *slot = serde_json::Value::Object(sealed);
    Ok(())
}

impl Command {
    /// The bytes a command is stored as, with every personal value sealed before it is written, so the stored command holds no
    /// plaintext (design.md section 10). A fact the act states of a unit or a node is sealed under that fact's own key, the key its
    /// fact row is sealed under (`Changed::value_id`), never a key of its own, so the one erasure that destroys the fact's key closes
    /// this copy too; the first copy of a value is the fact row's own bytes, and a later copy of the same value in this command
    /// takes a nonce of its own under the same key (`Sealed::copy`). A value no fact row holds sealed (a call's argument, a fact of
    /// the act's own parts) is sealed under the key of its place among those (`ValueId::command`). Each value is sealed in the
    /// fixed order the encoding walks, so a replay seals the same bytes (core-rules.md bar 2).
    ///
    /// # Errors
    /// As `encode`; the key service's refusal of a value it cannot seal; `ValueSealFailed` when a value has no number left
    /// (`Numbering`).
    pub fn encode_sealed(&self, wrap: &WrapKey, marks: &Marks<'_>) -> Result<Vec<u8>, Refusal> {
        if let Some(stored) = self.stored() {
            return Ok(stored.bytes().to_vec());
        }
        if let Origination::Written(written) = self.origination() {
            return self.encode_written_sealed(wrap, marks, written.as_ref());
        }
        let mut numbering = Numbering::of(wrap, self.content.transaction());
        let Marks { sensitive, kinds } = marks;
        // A call's argument is personal when the kind the wall holds binds it to a sensitive attribute; a call of a kind the wall does
        // not hold has all its arguments personal (`Personal::Unheld`), and a command that calls none has no argument to ask.
        let personal_arguments = match &self.content.calling {
            Realized::Kind(naming) => naming.personal(kinds, sensitive),
            Realized::Generic => Personal::Unheld,
        };
        let mut wrapped = false;
        let bytes = self.encode_with(&mut |at, value, put| {
            match at {
                Slot::Stated(holder, attribute) if sensitive.contains(&attribute) => {
                    wrapped = true;
                    numbering.stated(&holder, attribute, value)?.fact_value()?.put(put);
                }
                Slot::Act(attribute) if sensitive.contains(&attribute) => {
                    wrapped = true;
                    numbering.act_fact(attribute, value)?.fact_value()?.put(put);
                }
                Slot::Given(source) if personal_arguments.holds(&source) => {
                    wrapped = true;
                    numbering.given(personal_arguments.owner(&source), value)?.fact_value()?.put(put);
                }
                Slot::Stated(..) | Slot::Act(_) | Slot::Given(_) => value.put(put),
            }
            Ok(())
        })?;
        if !wrapped {
            return Ok(bytes);
        }
        let hash = self.hash()?;
        Ok(crate::command::bytes::envelope::wrap(hash, &bytes))
    }

    /// The stored bytes of a written command: its claim, the ids its parse issued and its body JSON with every sensitive fact value
    /// replaced by its sealed bytes under that fact's own key (stated facts, copies numbered as in `encode_sealed`) or under its
    /// command slot key (act facts and personal call arguments). Non-sensitive values and the reason stay as sent so the row reads
    /// back and replay parses it; the sealed value opens only under the key that seals the fact row.
    ///
    /// # Errors
    /// `Body` when the stored body is not the JSON the parse read; the key service's refusal of a value it cannot seal;
    /// `ValueSealFailed` when a value has no number left (`Numbering`).
    fn encode_written_sealed(&self, wrap: &WrapKey, marks: &Marks<'_>, written: &Written) -> Result<Vec<u8>, Refusal> {
        let mut body: serde_json::Value = serde_json::from_slice(written.body()).map_err(|_unread| Refusal::Body(crate::body::refusal::Refusal::NotJson))?;
        let sensitive = &marks.sensitive;
        let mut numbering = Numbering::of(wrap, self.content.transaction());
        let mut wrapped = false;
        let starts = body_array(&mut body, "starts")?;
        for (start, start_json) in self.content.starts.iter().zip(starts.iter_mut()) {
            let facts = body_array(start_json, "facts")?;
            let changed = Changed::Unit(start.unit());
            for (fact, fact_json) in start.facts().iter().zip(facts.iter_mut()) {
                let attribute = fact.attribute();
                if sensitive.contains(&attribute) {
                    wrapped = true;
                    put_sealed_json(fact_json, &numbering.stated(&changed, attribute, fact.value())?)?;
                }
            }
        }
        let changes = body_array(&mut body, "changes")?;
        for (change, change_json) in self.content.changes.iter().zip(changes.iter_mut()) {
            let facts = body_array(change_json, "facts")?;
            let holder = change.changed();
            for (fact, fact_json) in change.facts().iter().zip(facts.iter_mut()) {
                let attribute = fact.attribute();
                if sensitive.contains(&attribute) {
                    wrapped = true;
                    put_sealed_json(fact_json, &numbering.stated(&holder, attribute, fact.value())?)?;
                }
            }
        }
        let trigger_facts = body_array(&mut body, "trigger_facts")?;
        for (fact, fact_json) in self.trigger_facts().stated().zip(trigger_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                wrapped = true;
                put_sealed_json(fact_json, &numbering.act_fact(fact.attribute(), fact.value())?)?;
            }
        }
        let nodes_begun = body_array(&mut body, "nodes_begun")?;
        for (beginning, node_json) in self.content.links.begun().iter().zip(nodes_begun.iter_mut()) {
            let facts = body_array(node_json, "facts")?;
            let holder = Changed::Node(beginning.id());
            for (ask, fact_json) in beginning.facts().iter().zip(facts.iter_mut()) {
                match ask {
                    Ask::Fact { attribute, value } => {
                        if sensitive.contains(attribute) {
                            wrapped = true;
                            put_sealed_json(fact_json, &numbering.stated(&holder, *attribute, value)?)?;
                        }
                    }
                    Ask::Approval { .. } => {}
                }
            }
        }
        let action_facts = body_array(&mut body, "action_facts")?;
        for (fact, fact_json) in self.content.action_facts().stated().zip(action_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                wrapped = true;
                put_sealed_json(fact_json, &numbering.act_fact(fact.attribute(), fact.value())?)?;
            }
        }
        let transaction_facts = body_array(&mut body, "transaction_facts")?;
        for (fact, fact_json) in self.content.transaction_facts().stated().zip(transaction_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                wrapped = true;
                put_sealed_json(fact_json, &numbering.act_fact(fact.attribute(), fact.value())?)?;
            }
        }
        self.seal_written_call(&mut body, marks, &mut numbering, &mut wrapped)?;
        if !wrapped {
            return self.encode();
        }
        let sealed_body = serde_json::to_vec(&body).map_err(|_unwritten| Refusal::Body(crate::body::refusal::Refusal::ShapeWrong))?;
        let mut put = Vec::new();
        put.number(self.origination().number());
        written.received().put(&mut put);
        put.bytes(&sealed_body);
        put.count(written.ids().len());
        for each in written.ids() {
            put.id(*each);
        }
        let hash = self.presented_hash()?;
        Ok(crate::command::bytes::envelope::wrap(hash, &put))
    }

    /// Seal each personal argument of the written body's call, if the act calls a kind, under its owner attribute or its command
    /// slot, and mark `wrapped` when any argument was sealed.
    ///
    /// # Errors
    /// `Body(ShapeWrong)` when the body calls a kind and holds no call; `numbering`'s refusal of a value it cannot seal.
    fn seal_written_call(&self, body: &mut serde_json::Value, marks: &Marks<'_>, numbering: &mut Numbering<'_>, wrapped: &mut bool) -> Result<(), Refusal> {
        let Realized::Kind(naming) = &self.content.calling else {
            return Ok(());
        };
        let personal = naming.personal(marks.kinds, &marks.sensitive);
        // The command calls a kind, so its body holds the call: one that does not is refused, never stored with its arguments unsealed.
        let call = body.get_mut("call").and_then(|called| called.get_mut("kind")).ok_or(Refusal::Body(crate::body::refusal::Refusal::ShapeWrong))?;
        // The values one group of the call gives, sealed in its JSON array, each where `personal` says it is personal data.
        let mut seal = |group: &mut serde_json::Value, stated: &[(String, FactValue)], list: Option<&str>| -> Result<(), Refusal> {
            for ((name, value), argument_json) in stated.iter().zip(body_array(group, "arguments")?.iter_mut()) {
                let source = match list {
                    Some(list) => Source::Field { list, field: name },
                    None => Source::Argument(name),
                };
                if personal.holds(&source) {
                    *wrapped = true;
                    put_sealed_json(argument_json, &numbering.given(personal.owner(&source), value)?)?;
                }
            }
            Ok(())
        };
        let (_, _, _, stated) = naming.parts();
        seal(call, stated, None)?;
        // A body that gives no list names none (`CallBody::lists`), and a list it names is in the call in the body's order.
        if !naming.lists().is_empty() {
            for ((list, items), list_json) in naming.lists().iter().zip(body_array(call, "lists")?.iter_mut()) {
                for (item, item_json) in items.iter().zip(body_array(list_json, "items")?.iter_mut()) {
                    seal(item_json, item.facts(), Some(list))?;
                }
            }
        }
        Ok(())
    }
}
