//! A call names the operation kind; the wall writer takes the kind version from the kinds its wall holds, expands it, and checks the
//! grant against it (design.md 4.2: the wall writer expands the operation "from the declaration version it holds"). The caller hands
//! in no kind. Each good call has its refusals beside it, each checked by its own variant. No assert macro (clippy.toml): each
//! check returns `Result<(), Failure>`.

mod common;

use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use common::{Lane, World, applied, denied, lane, ok, run};
use engine::cause::Cause;
use engine::command::{Command, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::refusal::Rule;
use engine::writer::{Clock, Writer};
use node::refusal::Refusal as NodeRefusal;
use record::fact::Stance;
use support::failure::Failure;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::{Operation as Kind, Bound};
use unit::records::Sensitivity;
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::carry::carry;

/// The developer's kind: it starts a unit and places it in a node of its own, and needs the grant for Start.
const KIND: &str = "begin and place";

/// The kind's versions, the second the same expansion declared again: the project holds both, the wall moves to the last. Its Start
/// makes a unit of the agent kind in that kind's first state; its Join begins a node of the node kind with that unit, the node
/// stating the parameter `name` as its state, the fact of `attribute`. The writer makes both from the steps (call binding).
fn begin_and_place(project: Uuid, attribute: Uuid) -> Result<[Version<Kind>; 2], Failure> {
    let body = || -> Result<Kind, Failure> {
        let steps = vec![Bound::start("unit", common::AGENT, &[])?, Bound::join(NODE, "unit", &[], &[(attribute, "name")])?];
        Ok(Kind::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Operation::Start, steps, &[])?)
    };
    let (shelf, first) = Shelf::<Kind>::of(project).declared(KIND, body()?)?;
    let (_shelf, second) = shelf.declared(KIND, body()?)?;
    Ok([first, second])
}

/// The kind of the node a call begins: it is "open" and holds members that are "active", with no rule on counts.
const NODE: &str = "node";

fn node_kind(project: Uuid, state: Uuid) -> Result<Version<Membership>, Failure> {
    let body = Membership::stating(state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(Stating::declared)?;
    Ok(Shelf::<Membership>::of(project).declared(NODE, body)?.1)
}

/// A project and a wall of units. The project declares two versions of the kind and the wall moves to the second, so the wall holds the kind with version 2 in force.
async fn holding(lane: &Lane) -> Result<(World, Writer), Failure> {
    let mut world = World::generic();
    let mut founding = World::generic();
    // The project declares the attribute the wall's kinds name, so its founding act declares the wall's own attribute.
    founding.attribute = world.attribute;
    let (project, pwriter, defines) = fixture::lane::found_project(&lane.walls, founding, Clock::System).await?;
    let [first, second] = begin_and_place(defines.wall(), world.attribute)?;
    let taken = FactDeclaration::parse(&world.attribute.to_string(), &World::any_text())?;
    let covers = [&taken];
    let node = node_kind(defines.wall(), world.attribute)?;
    let declared_first = defines.defines(&first, covers)?;
    ok(pwriter.apply(carry(&project, &declared_first)?).await, "the project declares the kind")?;
    let declared_second = defines.defines(&second, covers)?;
    let second_act = applied(pwriter.apply(carry(&project, &declared_second)?).await, "the project declares its second version")?.transaction();
    let declared_node = defines.defines(&node, covers)?;
    let node_act = applied(pwriter.apply(carry(&project, &declared_node)?).await, "the project declares the node kind")?.transaction();
    let writer = fixture::lane::found_under(&lane.walls, &defines, &mut world, Clock::System).await?;
    ok(writer.apply(world.bootstrap()?).await, "the wall declares its attribute")?;
    let sealer = common::sealer_of(pwriter.wall());
    let second_sealed = support::declared_by(&lane.walls, &pwriter, second_act, &sealer).await?;
    let moved_second = defines.moved(&second, second_sealed, covers)?;
    ok(writer.apply(carry(&world, &moved_second)?).await, "the wall moves to the second version of the kind")?;
    let node_sealed = support::declared_by(&lane.walls, &pwriter, node_act, &sealer).await?;
    let moved_node = defines.moved(&node, node_sealed, covers)?;
    ok(writer.apply(carry(&world, &moved_node)?).await, "the wall moves to the node kind")?;
    Ok((world, writer))
}

/// The argument of the parameter `name`: the state the node begins in.
fn name() -> Result<FactValue, Failure> {
    Ok(FactValue::text("open")?)
}

/// The call's command: calling `kind` at `version` under `grant` with `arguments`, the writer making the unit and its node from the
/// kind's steps. Not `whole`: the call also hands in a start of its own, a change set beside the call, which no call carries.
fn call(world: &World, _wall: Uuid, kind: &str, version: i64, grant: Operation, arguments: &[(&str, FactValue)], whole: bool) -> Result<Command, Failure> {
    let command = world.command("calls the kind", Vec::new())?;
    if whole {
        return Ok(command.calling(kind, version, grant, arguments)?);
    }
    let starting = Starting::of_version(&world.agent_kind()?)?.stating(FactAsk::new(world.attribute, FactValue::text("active")?, Stance::Assert));
    Ok(command.starting(starting).calling(kind, version, grant, arguments)?)
}

#[test]
fn a_call_of_a_kind_the_wall_holds_is_applied_and_one_the_wall_does_not_hold_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (world, writer) = holding(&lane).await?;
        let wall = writer.wall();
        let _done = applied(writer.apply(call(&world, wall, KIND, 2, Operation::Start, &[("name", name()?)], true)?).await, "a call of the held kind at the version in force")?;
        denied(writer.apply(call(&world, wall, "a kind nobody declared", 1, Operation::Start, &[("name", name()?)], true)?).await, &Cause::Kind(Rule::OperationNotHeld), "a kind the wall does not hold")?;
        denied(writer.apply(call(&world, wall, KIND, 1, Operation::Start, &[("name", name()?)], true)?).await, &Cause::Kind(Rule::OperationVersionNotInForce), "a version one below the one in force")?;
        denied(writer.apply(call(&world, wall, KIND, 3, Operation::Start, &[("name", name()?)], true)?).await, &Cause::Kind(Rule::OperationVersionNotInForce), "a version one above the one in force")?;
        denied(writer.apply(call(&world, wall, common::AGENT, 1, Operation::Start, &[("name", name()?)], true)?).await, &Cause::Kind(Rule::OperationNotHeld), "a held kind that is not an operation")?;
        denied(writer.apply(call(&world, wall, KIND, 2, Operation::Start, &[], true)?).await, &Cause::Kind(Rule::Unit(unit::refusal::Refusal::ArgumentMissing)), "arguments that miss the held kind's parameter")
    })
}

#[test]
fn a_call_whose_steps_differ_from_the_held_version_is_refused() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (world, writer) = holding(&lane).await?;
        let wall = writer.wall();
        let _done = applied(writer.apply(call(&world, wall, KIND, 2, Operation::Start, &[("name", name()?)], true)?).await, "the held kind's steps, start and join")?;
        denied(writer.apply(call(&world, wall, KIND, 2, Operation::Start, &[("name", name()?)], false)?).await, &Cause::of_node(NodeRefusal::OperationNotOne), "a start alone is not the held kind's expansion")
    })
}
