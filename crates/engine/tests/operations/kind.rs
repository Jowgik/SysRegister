//! An act calls an operation kind: one operation, the kind's one grant, expanded into the primitives of its steps (design.md
//! 4.1: "an expansion into operations of the level below"; 4.5: "An act needs the grant for the operation called").

use crate::common::{OperationsWorld, Founded, Lane, World, act_node, applied, grant_node, lane, not_granted, ok, denied, run, shown};
use action::node::Used;
use action::operation::{Called, Operation};
use std::collections::BTreeSet;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::text;
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::writer::{Clock, Writer};
use fixture::ProjectWall;
use node::link::Beginning;
use node::refusal::Refusal as NodeRefusal;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::records::Sensitivity;
use unit::shelf::Shelf;
use unit::operations::{Operation as Kind, Bound};
pub(crate) use fixture::carry::carry;

const ALL: [Operation; 5] = [Operation::Declare, Operation::Start, Operation::Join, Operation::State, Operation::BeginKey];

/// The name the developer's kind is called by.
pub(crate) const KIND: &str = "begin and place";

/// The kind of the node a call begins: "open", holding members that are "active", with no rule on counts.
pub(crate) const NODE: &str = "node";

/// A node of the node kind, "open", begun by `starting` in the transaction of `command`.
fn begun(world: &World, command: &Command, starting: &Starting) -> Result<Beginning, String> {
    Ok(Beginning::by(world.wall, command.transaction(), 0, starting, record::start::Under::of(NODE, 1).map_err(shown)?)
        .map_err(shown)?
        .stating(node::fact::Ask::Fact { attribute: world.attribute, value: FactValue::text("open").map_err(shown)? }))
}

/// The wall holds the developer's kind and the node kind: a project wall declares them and the wall moves to them.
pub(crate) async fn hold(lane: &Lane, wall: &Founded, project: &Project) -> Result<(), String> {
    let id = project.writer.wall();
    let node = Membership::stating(wall.world.attribute, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)?;
    let (_shelf, node) = Shelf::<Membership>::of(id).declared(NODE, node).map_err(shown)?;
    let (_shelf, kind) = Shelf::<Kind>::of(id).declared(KIND, begin_and_place(wall.world.attribute)?).map_err(shown)?;
    let node_act = applied(project.writer.apply(carry(&project.world, &project.defines.defines(&node, &project.world.founded_declarations()?).map_err(shown)?)?).await, "the project declares the node kind")?.transaction();
    let kind_act = applied(project.writer.apply(carry(&project.world, &project.defines.defines(&kind, &project.world.founded_declarations()?).map_err(shown)?)?).await, "the project declares the kind")?.transaction();
    let node_sealed = support::declared_by(&lane.walls, &project.writer, node_act, &crate::common::sealer_of(project.writer.wall())).await?;
    let kind_sealed = support::declared_by(&lane.walls, &project.writer, kind_act, &crate::common::sealer_of(project.writer.wall())).await?;
    ok(wall.writer.apply(carry(&wall.world, &project.defines.moved(&node, node_sealed, &wall.world.founded_declarations()?).map_err(shown)?)?).await, "the wall moves to the node kind")?;
    ok(wall.writer.apply(carry(&wall.world, &project.defines.moved(&kind, kind_sealed, &wall.world.founded_declarations()?).map_err(shown)?)?).await, "the wall moves to the kind")
}

/// The project the wall's kinds are defined in, founded by `Lane::found_project`: its world, its writer and its wall as the value kinds
/// are defined by.
pub(crate) struct Project {
    world: World,
    writer: Writer,
    defines: ProjectWall,
}

/// A project that holds the developer's kinds and a wall of units under it (design.md 4.7, 8: a project is a product wall, and every
/// consumer under it holds the project's version), founded by `Lane::found_project` and `Lane::found_under`. The wall's first agent
/// holds `ALL`.
pub(crate) async fn founded(lane: &Lane) -> Result<(Founded, Project), String> {
    let mut world = crate::common::World::describing();
    world.withheld = engine::grant::operations().filter(|operation| !ALL.contains(operation)).collect();
    let mut seed = World::new();
    seed.attribute = world.attribute;
    let (project, writer, defines) = lane.found_project(seed, Clock::System).await?;
    let wall = lane.found_under(&defines, &mut world, Clock::System).await?;
    let agent = world.first_agent.clone().ok_or_else(|| String::from("the founded wall has no first agent"))?;
    let (founding, outcome) = (world.founding()?, world.founded()?);
    Ok((Founded { world, writer: wall, agent, founding, outcome, project: None, defines: None }, Project { world: project, writer, defines }))
}

/// The developer's kind: it starts a unit of the agent kind in that kind's first state and places it in a node of the node kind, the
/// parameter `name` the node's state, the fact of `attribute`, and needs the grant for Start. The writer makes both from the steps.
pub(crate) fn begin_and_place(attribute: Uuid) -> Result<Kind, String> {
    let steps = vec![Bound::start("unit", crate::common::AGENT, &[]).map_err(shown)?, Bound::join(NODE, "unit", &[], &[(attribute, "name")]).map_err(shown)?];
    Kind::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Operation::Start, steps, &[]).map_err(shown)
}

/// The call of `kind`: it hands only the argument of `name`, the state the node begins in; the writer starts the unit and begins
/// the node from the kind's steps.
pub(crate) fn call(world: &World, kind: &Kind) -> Result<Command, String> {
    let name = FactValue::text(text::parse("open").map_err(shown)?).map_err(shown)?;
    world.command("calls the kind", Vec::new())?.calling(KIND, 1, kind.grant(), &[("name", name)]).map_err(shown)
}

#[test]
fn correct_an_operation_kind_expanding_into_start_and_join_applies_as_one_act_with_the_kinds_own_grant() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let (wall, project) = founded(&lane).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        hold(&lane, &wall, &project).await?;
        let kind = begin_and_place(wall.world.attribute)?;
        let command = call(&wall.world, &kind)?;
        let done = applied(wall.writer.apply(command).await, "the act that calls the kind")?;
        let node = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        let wanted = grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        if node.called() != Called::One(Operation::Start) || node.used() != Used::of(wanted.id()) {
            return Err(format!("the act node records {node:?}, want one operation, Start, with the grant node {:?}", wanted.id()));
        }
        let started: Vec<record::start::Start<base::mark::Read>> =
            lane.walls.select(&wall.writer, &engine::read::Read::<record::start::Start<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let of_the_act: Vec<&record::start::Start<base::mark::Read>> = started.iter().filter(|row| row.tx() == done.transaction()).collect();
        if of_the_act.len() != 1 || of_the_act.iter().any(|row| row.under().name() != crate::common::AGENT) {
            return Err(format!("the act started {} units, want the one unit of the agent kind its Start step makes", of_the_act.len()));
        }
        Ok(())
    })
}

#[test]
fn enforced_an_agent_without_the_kinds_grant_is_refused_and_a_primitive_grant_of_a_step_does_not_stand_in() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let (wall, project) = founded(&lane).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        hold(&lane, &wall, &project).await?;
        let kind = begin_and_place(wall.world.attribute)?;
        // An agent that holds the grant of the other step, Join, only.
        let joiner = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&joiner)?).await, "start the agent")?;
        let join_grant = grant_node(&lane.walls, &wall.writer, Operation::Join).await?;
        ok(wall.writer.apply(wall.world.command("grants join", Vec::new())?.joining(&joiner, &join_grant)).await, "grant join")?;
        let acting = wall.world.as_agent(&wall.writer, joiner.unit()).await?;
        let command = call(&acting, &kind)?;
        denied(wall.writer.apply(command).await, not_granted(), "the Join grant does not stand in for the kind's Start grant")?;
        // An agent that holds the kind's own grant, Start, and not Join, calls it.
        let starter = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&starter)?).await, "start the second agent")?;
        let start_grant = grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        ok(wall.writer.apply(wall.world.command("grants start", Vec::new())?.joining(&starter, &start_grant)).await, "grant start")?;
        let acting = wall.world.as_agent(&wall.writer, starter.unit()).await?;
        let command = call(&acting, &kind)?;
        ok(wall.writer.apply(command).await, "the kind's own grant is the one grant the call needs")?;
        Ok(())
    })
}

#[test]
fn enforced_a_call_whose_content_is_not_the_kinds_expansion_is_refused() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let (wall, project) = founded(&lane).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        hold(&lane, &wall, &project).await?;
        let kind = begin_and_place(wall.world.attribute)?;
        let name = FactValue::text(text::parse("a name").map_err(shown)?).map_err(shown)?;
        let starting = wall.world.starting()?;
        let only_start = wall.world.command("calls the kind with only its start", Vec::new())?.starting(starting).calling(KIND, 1, kind.grant(), &[("name", name)]).map_err(shown)?;
        denied(wall.writer.apply(only_start).await, Cause::of_node(NodeRefusal::OperationNotOne), "a start alone is not the kind's expansion")?;
        Ok(())
    })
}

#[test]
fn compatible_a_primitive_call_records_its_operation_and_a_start_with_a_node_begun_without_a_kind_applies_as_a_mixed_act() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let (wall, project) = founded(&lane).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        hold(&lane, &wall, &project).await?;
        let single = wall.world.starting()?;
        let done = applied(wall.writer.apply(wall.world.starts(&single)?).await, "a start calls the one primitive")?;
        let node = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        if node.called() != Called::One(Operation::Start) {
            return Err(format!("a primitive call records {node:?}"));
        }
        let starting = wall.world.starting()?;
        let command = wall.world.command("starts and places with no kind", Vec::new())?;
        let node = begun(&wall.world, &command, &starting)?;
        let mixed = applied(wall.writer.apply(wall.world.delivered(command.starting(starting).beginning(node))?).await, "no kind, start and node begun in one act")?;
        let recorded = act_node(&lane.walls, &wall.writer, mixed.transaction()).await?;
        let want = Called::Many(BTreeSet::from([Operation::Start, Operation::Join]));
        if recorded.called() != want {
            return Err(format!("a mixed act records {:?}, want {want:?}", recorded.called()));
        }
        Ok(())
    })
}
