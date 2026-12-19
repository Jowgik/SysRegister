//! The held-out path of a stored nesting loop against Postgres (defects rows 13 and 40; docs/design.md section 2, "Nesting is
//! acyclic", and section 11; founder-rulings.md#place, "A"): a load with a loop, `Writer::looped()` naming it, a write refused
//! with JG1036, `Walls::roster` refusing it, and another node writing and reading beside it. The engine's own writes refuse a
//! loop (`Roster::admit`); a loop can still be in rows read from outside (an old backup, an older writer's bug), so the test
//! writes one membership row with the wall key's own tag and opens the wall again over it. One path, reused by both cases.

use crate::common::{Lane, World, node_open, node_under, ok, one, recorded, refused, run, shown};
use crate::tamper::{Attacker, Landed};
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::Starting;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use node::change::{Change, Numbered, Step};
use node::link::Beginning;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use node::roster::Joined;
use std::sync::Arc;
use store::stored::{Cell, Stored, Tagged};

/// The wall loaded again over a stored loop, and the node beside it that the second case writes and reads.
struct Scene {
    world: World,
    walls: Walls,
    writer: Writer,
    looped: Beginning,
    beside: Beginning,
    beside_first: Starting,
}

/// A node begun on `writer` with its first member `first`, and the node.
async fn began(world: &World, writer: &Writer, first: &Starting) -> Result<Beginning, String> {
    let command = world.command("a node begun", Vec::new())?;
    let node = Beginning::by(world.wall, command.transaction(), 0, first, node_under()?).map_err(shown)?.stating(node_open()?);
    ok(writer.apply(command.beginning(node.clone())).await, "a node begun by its first member")?;
    Ok(node)
}

/// A row neither the wall nor the engine wrote, making `node` a member of itself, given the wall key's own tag so the load
/// reads it: the stored loop the two cases stand on.
async fn forge_self_loop(world: &World, lane: &Lane, transaction: Uuid, node: Uuid) -> Result<(), String> {
    let numbered = Numbered::of(Member::Node(node), node, Step::Join, 1, 1_000_000, 1);
    let change = Change::stored(world.wall, transaction, 1_000_000, numbered, [0_u8; 32]).map_err(shown)?;
    let cells = change.cells().map_err(shown)?;
    let leaf = change.tag_leaf().map_err(shown)?;
    let tag = lane.keys.wall_key(world.wall).await.map_err(shown)?.tag(&leaf).map_err(shown)?;
    let attacker = Attacker::connect(&lane.url).await?;
    match attacker.insert::<Change>(&cells, &Cell::Leaf(tag)).await? {
        Landed::Accepted => Ok(()),
        Landed::Refused(why) => Err(format!("the memberships table refused the forged loop: {why}")),
    }
}

/// A wall of two real nodes with a stored self-loop on the first, loaded again from its recorded transaction: one path, so both
/// cases stand on the same scene.
async fn reopened_over_a_stored_loop() -> Result<Scene, String> {
    let mut world = World::mounting().with_nodes();
    let (lane, writer) = one(&mut world).await?;
    let (looped_member, beside_member) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
    ok(writer.apply(world.starts(&looped_member)?).await, "the member of the looped node starts")?;
    ok(writer.apply(world.starts(&beside_member)?).await, "the member of the node beside it starts")?;
    let looped = began(&world, &writer, &looped_member).await?;
    let beside = began(&world, &writer, &beside_member).await?;
    let header = recorded(&lane.walls, &writer).await?;
    let _closed = writer.close().await.map_err(shown)?;
    forge_self_loop(&world, &lane, looped.tx(), looped.id()).await?;
    let walls = fixture::lane::connect(&lane.url, 4, Arc::clone(&lane.keys)).await?;
    let writer = walls.open(&header, Clock::System).await.map_err(shown)?;
    Ok(Scene { world, walls, writer, looped, beside, beside_first: beside_member })
}

/// The outcome is a recorded refusal that names the node loop with exactly JG1036.
fn loop_refused(got: Result<Outcome, Refusal>, what: &str) -> Result<(), String> {
    let done = refused(got, Cause::of_node(NodeRefusal::NodeLoop), what)?;
    let code = done.cause().code();
    if code == "JG1036" { Ok(()) } else { Err(format!("{what}: the refusal names {code}, want JG1036")) }
}

// Defects row 13: a load with a loop, `Writer::looped()` naming it, a write refused with JG1036, `Walls::roster` refusing it.
#[test]
fn enforced_a_stored_loop_is_loaded_named_refused_and_unreadable() -> Result<(), String> {
    run(async {
        let scene = reopened_over_a_stored_loop().await?;
        let looped = scene.looped.id();
        match scene.writer.looped().await.map_err(shown)?.as_slice() {
            [only] if *only == looped => {}
            other => return Err(format!("the load names the looped nodes {other:?}, want [{looped}]")),
        }
        let joiner = scene.world.valued_starting(World::sides(true, true))?;
        ok(scene.writer.apply(scene.world.starts(&joiner)?).await, "a unit beside the loop starts")?;
        loop_refused(
            scene.writer.apply(scene.world.command("the unit joins the looped node", Vec::new())?.joining(&joiner, &scene.looped)).await,
            "a join at the looped node",
        )?;
        match scene.walls.roster(&scene.writer, &[looped], &[]).await {
            Err(Refusal::Node(NodeRefusal::NodeLoop)) => Ok(()),
            other => Err(format!("the roster of the looped node came back {other:?}, want the node loop's refusal")),
        }
    })
}

// Defects row 40: the same held-out path end to end, a stored loop loaded and refused, and another node writing and reading
// beside it.
#[test]
fn enforced_a_stored_loop_is_held_out_while_another_node_writes_and_reads_beside_it() -> Result<(), String> {
    run(async {
        let scene = reopened_over_a_stored_loop().await?;
        let looped = scene.looped.id();
        match scene.writer.looped().await.map_err(shown)?.as_slice() {
            [only] if *only == looped => {}
            other => return Err(format!("the load names the looped nodes {other:?}, want [{looped}]")),
        }
        let joiner = scene.world.valued_starting(World::sides(true, true))?;
        ok(scene.writer.apply(scene.world.starts(&joiner)?).await, "a unit beside the loop starts")?;
        loop_refused(
            scene.writer.apply(scene.world.command("the unit joins the looped node", Vec::new())?.joining(&joiner, &scene.looped)).await,
            "a join at the looped node",
        )?;
        let other = scene.world.valued_starting(World::sides(true, true))?;
        ok(scene.writer.apply(scene.world.starts(&other)?).await, "the other unit starts")?;
        ok(
            scene.writer.apply(scene.world.command("the unit joins the node beside the loop", Vec::new())?.joining(&other, &scene.beside)).await,
            "the node beside the loop takes a member",
        )?;
        let beside = scene.beside.id();
        let pairs = [(beside, Member::Record(scene.beside_first.unit())), (beside, Member::Record(other.unit()))];
        let roster = scene.walls.roster(&scene.writer, &[beside], &pairs).await.map_err(shown)?;
        let members = match roster.members(beside) {
            Joined::Ever(members) => members.len(),
            Joined::Never => 0,
        };
        if members != 2 {
            return Err(format!("the node beside the loop holds {members} members, want 2"));
        }
        match scene.walls.roster(&scene.writer, &[looped], &[]).await {
            Err(Refusal::Node(NodeRefusal::NodeLoop)) => Ok(()),
            other => Err(format!("the roster of the looped node came back {other:?}, want the node loop's refusal")),
        }
    })
}
