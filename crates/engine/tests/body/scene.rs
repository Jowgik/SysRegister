//! What the body tests share: a wall founded and run through its writer to the point where a body can ask something (the kinds declared,
//! the treasury and one unit started, all by commands made in Rust, so an act of the old form sits in the record beside the body's),
//! and the body as the developer writes it: every part named, each list present.

use crate::common::{Holder, Lane, RecordedWorld, World, founded, kind_name, shown};
use action::operation::Operation;
use engine::command::{Command, Unparsed, Written};
use engine::writer::{Clock, Writer};
use fixture::outcome::ok;
use serde_json::{Value, json};

/// A wall with its writer, the world that signs for it, the treasury and one unit that may hold but not owe.
pub(crate) struct Scene {
    pub(crate) world: World,
    pub(crate) lane: Lane,
    pub(crate) writer: Writer,
    pub(crate) treasury: Holder,
    pub(crate) unit: Holder,
}

impl Scene {
    /// The wall founded under its project, its two kinds in force, the treasury and the unit started, each by the act of a command made
    /// in Rust. The project declares each kind and the wall moves to it carrying that act sealed (design.md 4.7); the project's wall
    /// holds no unit.
    pub(crate) async fn built() -> Result<Self, String> {
        let mut world = World::new();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let (tight, open) = (world.kind_of(World::sides(false, true))?, world.kind_of(World::sides(true, true))?);
        let (start, unit) = world.starting_under(tight.clone())?;
        let treasury = Holder { unit: world.treasury()?, kind: open.clone() };
        let covers = world.covers()?;
        let first: Command = world.bootstrap()?.into();
        for (command, what) in [
            (first, "the declarations"),
            (world.moves_by(&tight, &covers, "moves to the kind that holds").await?, "the move to the kind that holds"),
            (world.moves_by(&open, &covers, "moves to the kind that owes and holds").await?, "the move to the kind that owes and holds"),
            (world.opens_treasury()?, "the treasury"),
            (world.starts(&start)?, "the unit"),
            (world.change(&unit, 50)?, "the value in the unit, an act of the old form that moves value"),
        ] {
            ok(writer.apply(command).await, what)?;
        }
        Ok(Self { world, lane, writer, treasury, unit })
    }

    /// A transfer of `amount` of the world's measure from the treasury to the unit, as a body names it.
    pub(crate) fn transfer(&self, amount: i64) -> Value {
        json!({"measure": self.world.measure.to_string(), "amount": amount, "from": self.treasury.unit.to_string(), "to": self.unit.unit.to_string()})
    }

    /// The start of a unit of the kind that owes and holds, by its name and version, in its state with one fact.
    pub(crate) fn start(&self) -> Value {
        json!({
            "kind": kind_name(World::sides(true, true)),
            "version": 1,
            "facts": [
                {"attribute": self.world.state_attribute().to_string(), "value": {"type": "text", "value": "active"}, "stance": "assert"},
                {"attribute": self.world.attribute.to_string(), "value": {"type": "text", "value": "a name"}, "stance": "assert"},
            ],
        })
    }

    /// A change of the unit `unit` that states or takes back (`stance`) the world's text fact `name`.
    pub(crate) fn change(&self, unit: base::id::Uuid, name: &str, stance: &str) -> Value {
        json!({
            "target": {"unit": unit.to_string()},
            "facts": [{"attribute": self.world.attribute.to_string(), "value": {"type": "text", "value": name}, "stance": stance}],
        })
    }
}

/// A body, every part named: the lists empty until a check fills one.
pub(crate) struct Body {
    parts: serde_json::Map<String, Value>,
}

impl Body {
    /// A body that asks for nothing: its reason and every list, empty.
    pub(crate) fn new() -> Self {
        let Value::Object(parts) = json!({
            "reason": "a body asks",
            "declarations": [],
            "kinds_declared": [],
            "nodes_begun": [],
            "transfers": [],
            "starts": [],
            "changes": [],
            "reads": [],
            "joins": [],
            "leaves": [],
            "keys_begun": [],
            "keys_ended": [],
            "trigger_facts": [],
            "trigger_under": "generic",
            "action_facts": [],
            "transaction_facts": [],
            "transaction_under": "generic",
            "call": "nothing",
        }) else {
            return Self { parts: serde_json::Map::new() };
        };
        Self { parts }
    }

    /// The body with `value` as the part named `part`.
    pub(crate) fn part(mut self, part: &str, value: Value) -> Self {
        let _replaced = self.parts.insert(String::from(part), value);
        self
    }

    /// The body with these transfers.
    pub(crate) fn transfers(self, value: Value) -> Self {
        self.part("transfers", value)
    }

    /// The body with these starts.
    pub(crate) fn starts(self, value: Value) -> Self {
        self.part("starts", value)
    }

    /// The body with these changes.
    pub(crate) fn changes(self, value: Value) -> Self {
        self.part("changes", value)
    }

    /// The body's exact bytes, as text.
    pub(crate) fn text(self) -> Result<String, String> {
        serde_json::to_string(&Value::Object(self.parts)).map_err(shown)
    }
}

/// The command that carries `body`, signed by the world's origin over the hash of the body's exact bytes, naming the action of
/// `operation`.
pub(crate) fn signed(world: &World, body: &str, operation: Operation) -> Result<Unparsed, String> {
    let bytes = body.as_bytes().to_vec();
    let received = world.received()?.sign(Written::hash_of(&bytes).map_err(shown)?, operation.action().map_err(shown)?).map_err(shown)?;
    Ok(Unparsed::new(received, bytes))
}
