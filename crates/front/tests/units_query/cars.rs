//! What the query tests stand on: a product with its sandbox wall holding the kinds `Car` and `Bike`, twelve cars started by the names of
//! their facts, and the signed read of a query.

use crate::harness::{Deployer, Reply, Server, KeyedWall};
use support::failure::Failure;
use crate::product::Made;
use action::operation::Operation;
use base::id::Uuid;
use serve::deploy::Target;
use contract::wire::Asked;
use serde_json::{Value, json};

/// The price, the year and the colour of each of the twelve cars, in the order they are started.
pub(crate) const STOCK: [(i64, i64, &str); 12] = [
    (5000, 2005, "red"),
    (1000, 2001, "blue"),
    (9000, 2009, "red"),
    (3000, 2003, "blue"),
    (7000, 2007, "red"),
    (2000, 2002, "blue"),
    (8000, 2008, "red"),
    (4000, 2004, "blue"),
    (6000, 2006, "red"),
    (10000, 2010, "blue"),
    (11000, 2011, "red"),
    (12000, 2012, "blue"),
];

/// The definitions file: a car with a price, a year, a colour and a sensitive owner, and a bike whose fact the car lacks.
fn definitions() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    let entity = |name: &str, facts: Vec<Value>| {
        json!({"name": name, "atom": "entity", "access": "open", "state": "status", "first": "listed", "steps": [{"from": "listed", "to": "sold"}, {"from": "sold", "to": "listed"}], "facts": facts})
    };
    let status = json!({"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["listed", "sold"]}))});
    json!({"kinds": [
        entity("Car", vec![
            status.clone(),
            json!({"name": "price", "sensitive": false, "required": true, "limits": {"type": "amount", "least": 0, "most": 100_000_000}}),
            json!({"name": "year", "sensitive": false, "required": true, "limits": {"type": "number", "least": 1900, "most": 2100}}),
            json!({"name": "color", "sensitive": false, "required": true, "limits": text(&json!("any"))}),
            json!({"name": "owner", "sensitive": true, "required": false, "limits": text(&json!("any"))}),
        ]),
        entity("Bike", vec![status, json!({"name": "wheels", "sensitive": false, "required": false, "limits": {"type": "number", "least": 1, "most": 4}})]),
    ]})
    .to_string()
}

/// A product with its sandbox wall holding the kinds, and the project the names are of.
pub(crate) struct Lot {
    pub(crate) server: Server,
    pub(crate) project: KeyedWall,
    pub(crate) sandbox: KeyedWall,
}

/// The act body asking for nothing, with `part` set to `value`.
fn body(reason: &str, part: &str, value: Value) -> Value {
    let mut body = json!({
        "reason": reason, "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [], "starts": [], "changes": [], "reads": [],
        "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [], "trigger_facts": [], "trigger_under": "generic", "action_facts": [],
        "transaction_facts": [], "transaction_under": "generic", "call": "nothing",
    });
    if let Value::Object(parts) = &mut body {
        let _earlier = parts.insert(String::from(part), value);
    }
    body
}

/// A fact written with its name.
pub(crate) fn fact(name: &str, value: &Value) -> Value {
    json!({"name": name, "value": value, "stance": "assert"})
}

/// A car's facts, by names.
fn car(price: i64, year: i64, color: &str) -> Value {
    json!({"kind": "Car", "facts": [
        fact("status", &json!({"type": "text", "value": "listed"})),
        fact("price", &json!({"type": "amount", "value": price})),
        fact("year", &json!({"type": "number", "value": year})),
        fact("color", &json!({"type": "text", "value": color})),
    ]})
}

impl Lot {
    /// The product, its sandbox wall with the kinds deployed, and the twelve cars started in one act: the units in the order started.
    pub(crate) fn stocked() -> Result<(Self, Vec<Uuid>), Failure> {
        let server = Server::start()?;
        let made = Made::started(&server)?;
        let sandbox = made.sandbox(&server)?;
        let answers = Deployer { server: &server, project: &made.project, wall: &sandbox, target: Target::Sandbox }.run(&definitions())?;
        if !answers.last().is_some_and(serve::deploy::DeployAnswer::done) {
            return Err(Failure::missing("end of the deploy", &answers));
        }
        let lot = Self { server, project: made.project, sandbox };
        let starts: Vec<Value> = STOCK.iter().map(|(price, year, color)| car(*price, *year, color)).collect();
        let units = lot.written(&body("stocks the lot", "starts", Value::Array(starts)), &Operation::Start)?.units()?;
        if units.len() != STOCK.len() {
            return Err(Failure::unequal("the count of cars started", &STOCK.len(), &units));
        }
        Ok((lot, units))
    }

    /// `body` written with names, turned into the engine's body, signed for `operation` and posted: the act's reply.
    pub(crate) fn written(&self, body: &Value, operation: &Operation) -> Result<Reply, Failure> {
        let text = body.to_string();
        let proof = self.sandbox.proof_json(Asked::Written.named(self.sandbox.wall, &text)?)?;
        let asked = json!({"project": self.project.wall.to_string(), "body": text, "proof": proof});
        let turned = self.server.send("POST", &format!("/v1/walls/{}/acts/named", self.sandbox.wall), None, Some(&asked))?;
        if turned.status != 200 {
            return Ok(turned);
        }
        self.sandbox.act_text(&self.server, &turned.text("body", "the translation")?, operation)
    }

    /// A change of the car `unit`: `name` stated as `value`.
    pub(crate) fn changed(&self, unit: Uuid, name: &str, value: &Value) -> Result<Reply, Failure> {
        let change = body("changes a car", "changes", json!([{"target": {"unit": unit.to_string()}, "facts": [fact(name, value)]}]));
        self.written(&change, &Operation::State)
    }

    /// The units of `kind` held to `query` (its JSON), signed as the front reads it, the query sent as it is.
    pub(crate) fn queried(&self, kind: &str, query: &Value) -> Result<Reply, Failure> {
        let text = query.to_string();
        let proof = self.sandbox.proof_json(Asked::Query.listing(self.sandbox.wall, &[String::from(kind), text.clone()])?)?;
        self.server.send("GET", &format!("/v1/walls/{}/units?kind={}&query={}", self.sandbox.wall, escaped(kind), escaped(&text)), Some(&proof), None)
    }

    /// The query as the project asks it: `project` is this lot's, `rest` the parts the test sets (`where`, `order`, `limit`, `after`).
    pub(crate) fn asking(&self, rest: &Value) -> Value {
        let mut query = json!({"project": self.project.wall.to_string()});
        if let (Value::Object(held), Value::Object(more)) = (&mut query, rest) {
            for (part, value) in more {
                let _earlier = held.insert(part.clone(), value.clone());
            }
        }
        query
    }
}

/// `text` percent-encoded as a query value.
pub(crate) fn escaped(text: &str) -> String {
    text.bytes()
        .map(|byte| if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b'.' || byte == b'~' { String::from(char::from(byte)) } else { format!("%{byte:02X}") })
        .collect()
}

/// The units a page lists, in its order.
pub(crate) fn listed(page: &Reply) -> Result<Vec<String>, Failure> {
    let units = page.body.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", page))?;
    units.iter().map(|unit| unit.get("unit").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("unit", unit))).collect()
}

/// The cursor of the next page, none on the last.
pub(crate) fn next(page: &Reply) -> Result<Option<String>, Failure> {
    let cursor = page.body.get("next").and_then(Value::as_str).ok_or_else(|| Failure::missing("next", page))?;
    Ok(if cursor.is_empty() { None } else { Some(String::from(cursor)) })
}
