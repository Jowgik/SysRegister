//! Adversarial (2026-11-14), the node atom: a revoke's leave row removed or changed around the engine (design.md section 3,
//! 4.5 and section 11). Taken from the node attacks of the main checkout.

use crate::common::{Lane, World, denied, ok, one, recorded, rows, run, shown, unsigned};
use crate::tamper::{Attacker, Landed, altered};
use action::operation::Operation;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::Starting;
use engine::grant::Row as GrantRow;
use engine::outcome::Outcome;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use node::Header as NodeHeader;
use node::change::{Change, Step};
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use sea_query::Iden;
use std::sync::Arc;
use store::grant::Column as GrantColumn;
use store::node::Column as NodeColumn;
use store::node::change::Column as MembershipColumn;
use store::stored::Stored;

fn cause(refusal: NodeRefusal) -> Cause {
    Cause::of_node(refusal)
}

async fn unit(world: &World, writer: &Writer) -> Result<Starting, String> {
    let starting = world.starting()?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    Ok(starting)
}

/// The world acting as `agent`, under a key of its own the first agent begins.
async fn as_agent(world: &World, writer: &Writer, agent: Uuid) -> Result<World, String> {
    let mut acting = world.clone();
    acting.key = id::issue();
    acting.secret = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
    acting.agent = agent;
    ok(writer.apply(world.command("begins the acting agent's key", Vec::new())?.beginning_key(acting.origin_key()?.public())).await, "the acting agent's key")?;
    Ok(acting)
}

fn recorded_refusal(got: Result<Outcome, engine::refusal::Refusal>, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Refused(_) | Outcome::Repeated(_)) => Ok(()),
        other => Err(format!("FAULT: {what}: want a recorded refusal, got {other:?}")),
    }
}

/// A wall whose helper was granted start, started a unit with it and had it revoked: the lane, the writer, the helper acting
/// and the leave row of the revoke.
async fn revoked() -> Result<(Lane, Writer, World, Change<base::mark::Read>), String> {
    let mut world = World::mounting().with_nodes();
    let (lane, writer) = one(&mut world).await?;
    let helper = unit(&world, &writer).await?;
    let start_grant = grant_node(&lane, &writer, Operation::Start).await?;
    ok(writer.apply(world.command("grants start", Vec::new())?.joining(&helper, &start_grant)).await, "the helper is granted start")?;
    let acting = as_agent(&world, &writer, helper.unit()).await?;
    ok(writer.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await, "the granted helper starts a unit")?;
    ok(writer.apply(world.command("revokes start", Vec::new())?.leaving(&helper, &start_grant)).await, "the revoke")?;
    denied(writer.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await, cause(NodeRefusal::NotGranted), "the good case: a start after the revoke")?;
    let changes: Vec<Change<base::mark::Read>> = rows(&lane.walls, &writer, MembershipColumn::Table).await?;
    let leave = changes
        .into_iter()
        .find(|change| change.node() == start_grant.id() && change.member() == Member::Record(helper.unit()) && change.step() == Step::Leave)
        .ok_or_else(|| String::from("the revoke wrote no leave row"))?;
    Ok((lane, writer, acting, leave))
}

/// The wall opened by a second engine, as a restart opens it, and audited.
async fn reopened(lane: &Lane, writer: &Writer) -> Result<(Walls, Writer), String> {
    let header = recorded(&lane.walls, writer).await?;
    let service: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let second = Walls::connect(&lane.url, 4, service, unsigned()).await.map_err(shown)?;
    let again = second.open(&header, Clock::System).await.map_err(shown)?;
    let _held = again.restore().await.map_err(shown)?;
    Ok((second, again))
}

#[test]
fn enforced_a_revoke_whose_leave_row_is_removed_in_the_store_gives_the_grant_back_to_no_writer() -> Result<(), String> {
    run(async {
        let (lane, writer, acting, leave) = revoked().await?;
        let removed = Attacker::connect(&lane.url).await?.remove::<Change>(&leave.cells().map_err(shown)?).await?;
        if removed != Landed::Accepted {
            return Err(format!("the database refused the removal: {removed:?}"));
        }
        let (_second, again) = reopened(&lane, &writer).await?;
        recorded_refusal(again.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await, "a start by the revoked helper after its leave row was removed")
    })
}

#[test]
fn enforced_a_revoke_whose_leave_row_is_changed_in_the_store_gives_the_grant_back_to_no_writer() -> Result<(), String> {
    run(async {
        let (lane, writer, acting, leave) = revoked().await?;
        let cells = leave.cells().map_err(shown)?;
        let names: Vec<String> = <Change>::columns().iter().map(Iden::to_string).collect();
        let at = names.iter().position(|column| column == "count_after").ok_or_else(|| String::from("no column count_after"))?;
        let old = cells.get(at).ok_or_else(|| String::from("a cell short"))?;
        let changed = Attacker::connect(&lane.url).await?.set::<Change>(&cells, at, &altered(old)?).await?;
        if changed != Landed::Accepted {
            return Err(format!("the database refused the change: {changed:?}"));
        }
        let (_second, again) = reopened(&lane, &writer).await?;
        recorded_refusal(again.apply(acting.starts(&acting.valued_starting(World::sides(true, true))?)?).await, "a start by the revoked helper after its leave row failed its tag")
    })
}

/// The grant node of `operation` the founding act began.
pub(crate) async fn grant_node(lane: &Lane, writer: &Writer, operation: Operation) -> Result<NodeHeader<base::mark::Read>, String> {
    let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, writer, GrantColumn::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| format!("no grant node for {operation:?}"))?;
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))
}
