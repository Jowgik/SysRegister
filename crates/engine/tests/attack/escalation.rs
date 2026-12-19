//! Adversarial (2026-11-15), a grant reached around the gate (design.md 4.5: "A grant names an operation at a level. An act
//! needs the grant for the operation called. Grants at lower levels are not implied"; E1, E2; engine::grant: "no act gives a
//! grant its agent does not hold"). An agent that holds one grant asks for what only another agent's grants allow.

use crate::common::{Lane, World, denied, ok, one, rows, run, shown};
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::grant::Row as GrantRow;
use engine::outcome::Outcome;
use engine::writer::Writer;
use node::Header as NodeHeader;
use node::refusal::Refusal as NodeRefusal;
use store::grant::Column as GrantColumn;
use store::node::Column as NodeColumn;
use trigger::key::{KeyNamed, OriginKey};

/// A key's id and secret: an origin key is made again from them each time it signs, since it has one owner.
struct Held {
    id: Uuid,
    secret: Vec<u8>,
}

impl Held {
    fn new() -> Self {
        Self { id: id::issue(), secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect() }
    }

    /// The origin key of `world`'s origin under this id and secret, naming `agent`.
    fn naming(&self, world: &World, agent: Uuid) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => self.id, KeyNamed::Agent => agent }, &self.secret).map_err(shown)
    }
}

/// The world acting as `agent`.
fn acting_as(world: &World, agent: Uuid) -> World {
    let mut acting = world.clone();
    acting.agent = agent;
    acting
}

/// A command that starts a unit, signed by `key` as `acting`'s agent.
fn starts_under(acting: &World, key: OriginKey) -> Result<Command, String> {
    Ok(Command::new(acting.received_with(key)?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(acting.valued_starting(World::sides(true, true))?))
}

#[test]
fn enforced_an_agent_holding_only_begin_key_cannot_begin_a_key_for_an_agent_holding_more_and_act_as_it() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let helper: Starting = world.starting()?;
        ok(writer.apply(world.starts(&helper)?).await, "the helper started")?;
        let begin_key = grant_node(&lane, &writer, Operation::BeginKey).await?;
        ok(writer.apply(world.command("grants begin key", Vec::new())?.joining(&helper, &begin_key)).await, "the helper is granted BeginKey only")?;
        let helpers = Held::new();
        ok(
            writer.apply(world.command("the helper's key", Vec::new())?.beginning_key(helpers.naming(&world, helper.unit())?.public())).await,
            "the first agent begins the helper's key",
        )?;
        let helper_acting = acting_as(&world, helper.unit());
        denied(
            writer.apply(starts_under(&helper_acting, helpers.naming(&world, helper.unit())?)?).await,
            Cause::of_node(NodeRefusal::NotGranted),
            "the good case: the helper may not start a unit",
        )?;
        let stolen = Held::new();
        let begins = Command::new(helper_acting.received_with(helpers.naming(&world, helper.unit())?)?, String::from("begins a key for the first agent"), Vec::new())
            .map_err(shown)?
            .beginning_key(stolen.naming(&world, world.agent)?.public());
        let began = writer.apply(begins).await;
        match writer.apply(starts_under(&world, stolen.naming(&world, world.agent)?)?).await {
            Ok(Outcome::Applied(done)) => Err(format!(
                "FAULT: holding only BeginKey, the helper began a key naming the first agent ({began:?}) and, signing with it, started a unit under the first agent's grants: {}",
                done.transaction()
            )),
            _refused_or_unproven => Ok(()),
        }
    })
}

#[test]
fn enforced_the_first_agent_holding_every_grant_begins_a_key_for_a_helper_and_the_helpers_signed_command_applies() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let helper: Starting = world.starting()?;
        ok(writer.apply(world.starts(&helper)?).await, "the helper started")?;
        let start = grant_node(&lane, &writer, Operation::Start).await?;
        ok(writer.apply(world.command("grants start", Vec::new())?.joining(&helper, &start)).await, "the helper is granted Start")?;
        let helpers = Held::new();
        ok(
            writer.apply(world.command("the helper's key", Vec::new())?.beginning_key(helpers.naming(&world, helper.unit())?.public())).await,
            "the first agent, holding every grant, begins the helper's key",
        )?;
        ok(writer.apply(starts_under(&acting_as(&world, helper.unit()), helpers.naming(&world, helper.unit())?)?).await, "the helper's signed start applies")
    })
}

/// The grant node of `operation` the founding act began.
pub(crate) async fn grant_node(lane: &Lane, writer: &Writer, operation: Operation) -> Result<NodeHeader<base::mark::Read>, String> {
    let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, writer, GrantColumn::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| format!("no grant node for {operation:?}"))?;
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))
}
