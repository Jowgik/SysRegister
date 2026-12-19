//! The turning of an act body's names into ids.

use super::translating::Translating;
use contract::refusal::Refusal;
use engine::kind_rules::kinds::HeldKind;
use serde_json::Value;

const STARTS: &str = "starts";
const CHANGES: &str = "changes";
const FACTS: &str = "facts";
const KIND: &str = "kind";
const VERSION: &str = "version";
const NAME: &str = "name";
const ATTRIBUTE: &str = "attribute";

impl Translating<'_> {
    /// The body `text` with each fact of its starts and changes named by an attribute, and each start's version stated.
    pub(super) fn body(&self, text: &str) -> Result<Value, Refusal> {
        let mut parsed: Value = serde_json::from_str(text).map_err(|_unreadable| Refusal::BodyNotJson)?;
        let Value::Object(parts) = &mut parsed else {
            return Err(Refusal::BodyNotJson);
        };
        if let Some(Value::Array(starts)) = parts.get_mut(STARTS) {
            for start in starts {
                self.start(start)?;
            }
        }
        if let Some(Value::Array(changes)) = parts.get_mut(CHANGES) {
            for change in changes {
                self.facts_of(change)?;
            }
        }
        Ok(parsed)
    }

    /// A start's facts by attribute, and its kind's version in force when it states none.
    fn start(&self, start: &mut Value) -> Result<(), Refusal> {
        self.facts_of(start)?;
        let Value::Object(fields) = start else {
            return Ok(());
        };
        if fields.contains_key(VERSION) {
            return Ok(());
        }
        if let Some(Value::String(kind)) = fields.get(KIND) {
            let stated = self.kinds.in_force(kind).map(HeldKind::version).ok_or(Refusal::KindUnknown)?;
            let _none = fields.insert(String::from(VERSION), Value::from(stated));
        }
        Ok(())
    }

    /// The facts `holder` carries, each by attribute.
    fn facts_of(&self, holder: &mut Value) -> Result<(), Refusal> {
        if let Value::Object(fields) = holder
            && let Some(Value::Array(facts)) = fields.get_mut(FACTS)
        {
            for fact in facts {
                self.fact(fact)?;
            }
        }
        Ok(())
    }

    /// A fact that names its attribute by `name`, named by the attribute the project's derivation gives the name, which the wall must
    /// declare. A fact that names no `name` is left as it is; one that names both is no fact.
    fn fact(&self, fact: &mut Value) -> Result<(), Refusal> {
        let Value::Object(fields) = fact else {
            return Ok(());
        };
        let named = match fields.remove(NAME) {
            Some(Value::String(name)) => name,
            Some(_other) => return Err(Refusal::BodyNotJson),
            None => return Ok(()),
        };
        if fields.contains_key(ATTRIBUTE) {
            return Err(Refusal::BodyNotJson);
        }
        let attribute = self.names.resolve(&named, self.standing).map_err(Refusal::Definitions)?;
        let _none = fields.insert(String::from(ATTRIBUTE), Value::String(attribute.to_string()));
        Ok(())
    }
}
