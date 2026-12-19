//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it. The world is the fixture's mounting world
//! (`fixture::World::mounting`); what only these tests do with it is `Attack`.

use base::text;
use engine::declaration::fact::FactDeclaration;
use engine::command::Command;
use engine::writer::{Clock, Writer};
use base::fact::{FactType, FactValue};
use base::id::Uuid;
pub(crate) use fixture::lane::{Lane, founded, lane, recorded, rows, unsigned};
pub(crate) use fixture::outcome::{denied, refused};
pub(crate) use fixture::outcome::{applied, ok, run, shown};
pub(crate) use fixture::world::{AGENT, World};
pub(crate) use fixture::mounted::{Mounting, one};
pub(crate) use fixture::shared::{node_open, node_under};

/// The name of the Transaction kind the acts of these tests that state a transaction fact are under.
pub(crate) const STATED: &str = "stated";

/// The name of the signed Trigger kind the tests that state a fact on a trigger move the wall to: it describes the attributes they state.
pub(crate) const SIGNING: &str = "signing";

/// The name of the Operation kind whose call starts one unit of the agent kind.
pub(crate) const REGISTERING: &str = "registering";

/// The name of the Operation kind whose call states a fact on a unit handed in.
pub(crate) const NOTING: &str = "noting";

/// `attributes`, each not sensitive: what a kind of an act names to describe them.
fn unmarked(attributes: &[Uuid]) -> Vec<(Uuid, unit::records::Sensitivity)> {
    attributes.iter().map(|attribute| (*attribute, unit::records::Sensitivity::NotSensitive)).collect()
}

/// What only the attack tests do with a world: the kinds of their acts, the commands that call them, and the moves to the kinds the
/// project declares on demand.
pub(crate) trait Attack {
    /// The Transaction kind `STATED`: it allows a value, a fact and a membership, and describes `attributes`, each not sensitive, and
    /// no other. The wall must declare each of them before it moves to the kind.
    fn stated_kind(attributes: &[Uuid]) -> Result<unit::transactions::Transaction, String> {
        unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Value, unit::transactions::Effect::Fact, unit::transactions::Effect::Membership], &unmarked(attributes)).map_err(shown)
    }

    /// The command by which the wall moves to the version 1 of the kind `name` with `body`, a kind of any class, as the project
    /// declares it first. `also` are the attributes the kind names that the world does not describe and a test declares itself: the
    /// declarations stand for them as for the world's own.
    fn moves_to<B: unit::shelf::Body + Clone>(&self, reason: &str, name: &str, body: B, also: &[Uuid]) -> impl std::future::Future<Output = Result<Command, String>>;

    /// The command by which the wall moves to the signed Trigger kind `SIGNING`, which describes `attributes`, each not sensitive, and
    /// no other, as the project declares it first: the move act is the one door (founder, 2026-12-17: the old door retired). The wall
    /// must declare each attribute first.
    fn declares_signing(&self, attributes: &[Uuid]) -> impl std::future::Future<Output = Result<Command, String>>;

    /// The Operation kind `REGISTERING`: its one step starts a unit of the agent kind, stating the world's attribute with the
    /// parameter `name`; its actions may state `attributes`, each not sensitive, and no other.
    fn registering_kind(&self, attributes: &[Uuid]) -> Result<unit::operations::Operation, String>;

    /// The Operation kind `NOTING`: its one step states the world's attribute on the unit handed in as `unit`, of the kind of a unit that
    /// owes and holds (`valued_starting`), with the parameter `note`; its actions may state `attributes`, each not sensitive, and no
    /// other.
    fn noting_kind(&self, attributes: &[Uuid]) -> Result<unit::operations::Operation, String>;

    /// The command that calls `REGISTERING`: one unit of the agent kind is started by the call's own step, no start beside it.
    fn registers(&self, reason: &str) -> Result<Command, String>;

    /// The command that calls `NOTING`, handing in `unit`: it states `note` on it, and no change is beside the call.
    fn notes(&self, reason: &str, unit: Uuid, note: &str) -> Result<Command, String>;
}

impl Attack for World {
    async fn moves_to<B: unit::shelf::Body + Clone>(&self, reason: &str, name: &str, body: B, also: &[Uuid]) -> Result<Command, String> {
        let version = unit::shelf::Shelf::<B>::of(self.project).declared(name, body).map_err(shown)?.1;
        let mut declared = self.covers()?;
        for attribute in also {
            declared.push(FactDeclaration::parse(&attribute.to_string(), &World::any_text()).map_err(shown)?);
        }
        self.moves_by(&version, &declared, reason).await
    }

    async fn declares_signing(&self, attributes: &[Uuid]) -> Result<Command, String> {
        let mut body = unit::triggers::Trigger::new(unit::triggers::Origin::Signed);
        for attribute in attributes {
            body = body.with(*attribute, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        self.moves_to("moves to the signed trigger kind", SIGNING, body, attributes).await
    }

    fn registering_kind(&self, attributes: &[Uuid]) -> Result<unit::operations::Operation, String> {
        let steps = vec![unit::operations::Bound::start("unit", AGENT, &[(self.attribute, "name")]).map_err(shown)?];
        unit::operations::Operation::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], action::operation::Operation::Start, steps, &unmarked(attributes)).map_err(shown)
    }

    fn noting_kind(&self, attributes: &[Uuid]) -> Result<unit::operations::Operation, String> {
        let steps = vec![unit::operations::Bound::state("unit", &[(self.attribute, "note")]).map_err(shown)?];
        let parameters = [("note", unit::operations::ParameterType::Fact(FactType::Text)), ("unit", unit::operations::ParameterType::Unit(String::from(World::valued_name(World::sides(true, true)))))];
        unit::operations::Operation::declared(&parameters, action::operation::Operation::State, steps, &unmarked(attributes)).map_err(shown)
    }

    fn registers(&self, reason: &str) -> Result<Command, String> {
        self.command(reason, Vec::new())?.calling(REGISTERING, 1, action::operation::Operation::Start, &[("name", FactValue::text(text::parse("a name").map_err(shown)?).map_err(shown)?)]).map_err(shown)
    }

    fn notes(&self, reason: &str, unit: Uuid, note: &str) -> Result<Command, String> {
        let argument = FactValue::text(text::parse(note).map_err(shown)?).map_err(shown)?;
        self.command(reason, Vec::new())?.calling_handing(NOTING, 1, action::operation::Operation::State, &[("note", argument)], &[("unit", unit)]).map_err(shown)
    }
}

/// Two worlds of one engine, each with its own wall founded, its first command applied and its treasury started.
pub(crate) async fn two_walls() -> Result<(World, World, Lane, Writer, Writer), String> {
    let (mut world, mut other) = (World::mounting().with_nodes(), World::mounting().with_nodes());
    let both = lane().await?;
    let here = both.found(&mut world, Clock::System).await?;
    let there = both.found(&mut other, Clock::System).await?;
    world.boot(&here).await?;
    other.boot(&there).await?;
    ok(here.apply(world.opens_treasury()?).await, "the treasury of the first wall")?;
    ok(there.apply(other.opens_treasury()?).await, "the treasury of the second wall")?;
    Ok((world, other, both, here, there))
}

/// The members a roster holds under a node, as the list the checks compare: a node no row ever joined holds none.
pub(crate) fn listed(joined: node::roster::Joined<'_, node::member::Member>) -> Vec<node::member::Member> {
    match joined {
        node::roster::Joined::Ever(members) => members.iter().cloned().collect(),
        node::roster::Joined::Never => Vec::new(),
    }
}
