//! The sealing of a command's personal values as it is stored.

use crate::command::bytes::marks::Marks;
use crate::command::bytes::slot::Slot;
use crate::command::changing::Changed;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::command::written::Written;
use crate::grant::Personal;
use crate::keys::{Sealed, ValueId, WrapKey};
use crate::refusal::Refusal;
use base::codec::{Part, Put};
use base::fact::FactValue;
use base::id::Uuid;
use node::fact::Ask;
use std::collections::BTreeMap;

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
fn put_sealed_json(object: &mut serde_json::Value, bytes: &[u8]) -> Result<(), Refusal> {
    let slot = object.get_mut("value").ok_or(Refusal::Body(crate::body::refusal::Refusal::ShapeWrong))?;
    let mut sealed = serde_json::Map::new();
    let _kind = sealed.insert(String::from("type"), serde_json::Value::String(String::from("bytes")));
    let numbers = bytes.iter().map(|byte| serde_json::Value::Number(u64::from(*byte).into())).collect();
    let _data = sealed.insert(String::from("value"), serde_json::Value::Array(numbers));
    *slot = serde_json::Value::Object(sealed);
    Ok(())
}

/// Seal `value` under its command slot key and put it as the body's value; `slot` moves to the next place.
///
/// # Errors
/// The key service's refusal of a value it cannot seal; `Body(ShapeWrong)` when the object holds no value field.
fn put_unheld_json(slot: &mut u64, wall: Uuid, tx: Uuid, wrap: &WrapKey, value: &FactValue, object: &mut serde_json::Value) -> Result<(), Refusal> {
    let id = ValueId::command(wall, tx, *slot);
    *slot = slot.saturating_add(1);
    let sealed = Sealed::of(wrap, &id, value)?;
    put_sealed_json(object, sealed.bytes())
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
    /// As `encode`; the key service's refusal of a value it cannot seal.
    pub fn encode_sealed(&self, wall: Uuid, wrap: &WrapKey, marks: &Marks<'_>) -> Result<Vec<u8>, Refusal> {
        if let Origination::Written(written) = self.origination() {
            return self.encode_written_sealed(wall, wrap, marks, written.as_ref());
        }
        let tx = self.content.transaction();
        let mut slot = 0_u64;
        // How many copies of each stated fact's value this command has sealed so far: the number of the next copy.
        let mut copies: BTreeMap<ValueId, u64> = BTreeMap::new();
        let Marks { sensitive, kinds } = marks;
        // A call's argument is personal when the kind the wall holds binds it to a sensitive attribute; a call of a kind the wall does
        // not hold has all its arguments personal (`Personal::Unheld`), and a command that calls none has no argument to ask.
        let personal_arguments = match &self.content.calling {
            Realized::Kind(naming) => naming.personal(kinds, sensitive),
            Realized::Generic => Personal::Unheld,
        };
        self.encode_with(&mut |at, value, put| {
            match at {
                Slot::Stated(holder, attribute) if sensitive.contains(&attribute) => {
                    let id = holder.value_id(wall, tx, attribute);
                    let next = copies.entry(id.clone()).or_insert(0);
                    let copy = *next;
                    *next = copy.saturating_add(1);
                    Sealed::copy(wrap, &id, copy, value)?.fact_value()?.put(put);
                }
                Slot::Act(attribute) if sensitive.contains(&attribute) => Self::put_unheld(wrap, ValueId::command(wall, tx, slot), &mut slot, value, put)?,
                Slot::Argument(name) if personal_arguments.holds(name) => Self::put_unheld(wrap, ValueId::command(wall, tx, slot), &mut slot, value, put)?,
                Slot::Stated(..) | Slot::Act(_) | Slot::Argument(_) => value.put(put),
            }
            Ok(())
        })
    }


    /// The stored bytes of a written command: its claim, the ids its parse issued and its body JSON with every sensitive fact value
    /// replaced by its sealed bytes under that fact's own key (stated facts, copies numbered as in `encode_sealed`) or under its
    /// command slot key (act facts and personal call arguments). Non-sensitive values and the reason stay as sent so the row reads
    /// back and replay parses it; the sealed value opens only under the key that seals the fact row.
    ///
    /// # Errors
    /// `Body` when the stored body is not the JSON the parse read; the key service's refusal of a value it cannot seal.
    fn encode_written_sealed(&self, wall: Uuid, wrap: &WrapKey, marks: &Marks<'_>, written: &Written) -> Result<Vec<u8>, Refusal> {
        let mut body: serde_json::Value = serde_json::from_slice(written.body()).map_err(|_unread| Refusal::Body(crate::body::refusal::Refusal::NotJson))?;
        let tx = self.content.transaction;
        let sensitive = &marks.sensitive;
        let mut copies: BTreeMap<ValueId, u64> = BTreeMap::new();
        let mut slot = 0_u64;
        let starts = body_array(&mut body, "starts")?;
        for (start, start_json) in self.content.starts.iter().zip(starts.iter_mut()) {
            let facts = body_array(start_json, "facts")?;
            let changed = Changed::Unit(start.unit());
            for (fact, fact_json) in start.facts().iter().zip(facts.iter_mut()) {
                let attribute = fact.attribute();
                if sensitive.contains(&attribute) {
                    let id = changed.value_id(wall, tx, attribute);
                    let next = copies.entry(id.clone()).or_insert(0);
                    let copy = *next;
                    *next = copy.saturating_add(1);
                    let sealed = Sealed::copy(wrap, &id, copy, fact.value())?;
                    put_sealed_json(fact_json, sealed.bytes())?;
                }
            }
        }
        let changes = body_array(&mut body, "changes")?;
        for (change, change_json) in self.content.changes.iter().zip(changes.iter_mut()) {
            let facts = body_array(change_json, "facts")?;
            let changed = change.changed();
            for (fact, fact_json) in change.facts().iter().zip(facts.iter_mut()) {
                let attribute = fact.attribute();
                if sensitive.contains(&attribute) {
                    let id = changed.value_id(wall, tx, attribute);
                    let next = copies.entry(id.clone()).or_insert(0);
                    let copy = *next;
                    *next = copy.saturating_add(1);
                    let sealed = Sealed::copy(wrap, &id, copy, fact.value())?;
                    put_sealed_json(fact_json, sealed.bytes())?;
                }
            }
        }
        let trigger_facts = body_array(&mut body, "trigger_facts")?;
        for (fact, fact_json) in self.trigger_facts().stated().zip(trigger_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                put_unheld_json(&mut slot, wall, tx, wrap, fact.value(), fact_json)?;
            }
        }
        let nodes_begun = body_array(&mut body, "nodes_begun")?;
        for (beginning, node_json) in self.content.links.begun().iter().zip(nodes_begun.iter_mut()) {
            let facts = body_array(node_json, "facts")?;
            for (ask, fact_json) in beginning.facts().iter().zip(facts.iter_mut()) {
                match ask {
                    Ask::Fact { attribute, value } => {
                        if sensitive.contains(attribute) {
                            put_unheld_json(&mut slot, wall, tx, wrap, value, fact_json)?;
                        }
                    }
                    Ask::Approval { .. } => {}
                }
            }
        }
        let action_facts = body_array(&mut body, "action_facts")?;
        for (fact, fact_json) in self.content.action_facts().stated().zip(action_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                put_unheld_json(&mut slot, wall, tx, wrap, fact.value(), fact_json)?;
            }
        }
        let transaction_facts = body_array(&mut body, "transaction_facts")?;
        for (fact, fact_json) in self.content.transaction_facts().stated().zip(transaction_facts.iter_mut()) {
            if sensitive.contains(&fact.attribute()) {
                put_unheld_json(&mut slot, wall, tx, wrap, fact.value(), fact_json)?;
            }
        }
        if let Realized::Kind(naming) = &self.content.calling {
            let personal = naming.personal(marks.kinds, sensitive);
            if let Some(call) = body.get_mut("call").and_then(|called| called.get_mut("kind")) {
                let arguments = body_array(call, "arguments")?;
                let (_, _, _, stated) = naming.parts();
                for ((parameter, value), argument_json) in stated.iter().zip(arguments.iter_mut()) {
                    if personal.holds(parameter.as_str()) {
                        put_unheld_json(&mut slot, wall, tx, wrap, value, argument_json)?;
                    }
                }
            }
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
        Ok(put)
    }

    /// A personal value no fact row holds sealed, sealed under `id`, the key of its place among those, and written; `slot` moves to
    /// the next place.
    ///
    /// # Errors
    /// The key service's refusal of a value it cannot seal.
    fn put_unheld(wrap: &WrapKey, id: ValueId, slot: &mut u64, value: &FactValue, put: &mut Vec<u8>) -> Result<(), Refusal> {
        *slot = slot.saturating_add(1);
        Sealed::of(wrap, &id, value)?.fact_value()?.put(put);
        Ok(())
    }
}
