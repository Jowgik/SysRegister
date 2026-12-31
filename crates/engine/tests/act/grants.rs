//! Grants (docs/design.md, 4.5 and E2): an act needs the grant for the operation it calls, each refusal beside its good case.

use crate::common::{ActFounded, ActWorld, World, act_node, applied, found, grant_node, lane, lane_of, not_granted, ok, outside_count, refused, denied, rows, run};
use support::failure::Failure;
use action::node::Used;
use node::refusal::Refusal as NodeRefusal;
use action::operation::{Called, Level, Operation};
use engine::cause::Cause;
use engine::command::Founding;
use engine::command::Declare;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use node::fact::{Ask, Decision};
use node::link::Beginning;
use base::id as attribute;
use engine::refusal::Refusal;
use engine::writer::Clock;

const ALL: [Operation; 5] = [Operation::Declare, Operation::Start, Operation::Join, Operation::Leave, Operation::BeginKey];

#[test]
fn enforced_an_agent_with_the_grant_acts_and_an_agent_without_it_is_refused_and_recorded() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "the first agent declares: it holds the grant")?;
        // A unit the first agent starts, which holds no grant, acts.
        let other = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&other)?).await, "the first agent starts a unit")?;
        let acting = wall.world.as_agent(&wall.writer, other.unit()).await?;
        let attempt = acting.starting()?;
        let refusal = refused(wall.writer.apply(acting.starts(&attempt)?).await, &not_granted(), "an agent with no grant")?;
        let recorded = act_node(&lane.walls, &wall.writer, refusal.transaction()).await?;
        if recorded.used() != Used::Nothing || recorded.called() != Called::One(Operation::Start) || recorded.level() != Level::Unit {
            return Err(Failure::unequal("what the refused act's node records", &(Used::Nothing, Operation::Start, Level::Unit), &recorded));
        }
        Ok(())
    })
}

#[test]
fn correct_the_grant_used_is_recorded_in_the_act_node_and_is_the_grant_for_the_operation() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        let done = applied(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let node = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        let wanted = grant_node(&lane.walls, &wall.writer, Operation::Declare).await?;
        if node.used() != Used::of(wanted.id()) || node.called() != Called::One(Operation::Declare) {
            return Err(Failure::unequal("the grant node and the operation the act node records", &(wanted.id(), Operation::Declare), &node));
        }
        Ok(())
    })
}

#[test]
fn correct_a_grant_is_not_implied_by_another_grant() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &[Operation::Declare]).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare: granted")?;
        let unit = wall.world.starting()?;
        denied(wall.writer.apply(wall.world.starts(&unit)?).await, &not_granted(), "start: only declare is granted")?;
        Ok(())
    })
}

#[test]
fn enforced_the_wall_is_founded_once_and_no_other_act_may_be_its_first() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world.clone(), &ALL).await?;
        // A second founding of the founded wall, by a unit it starts now, is refused.
        let again = wall.world.starting()?;
        let carried = wall.world.kind_carried()?;
        let founding = wall.world.declared_at(Founding::new(wall.world.received()?, String::from("founds it again"), again, &carried)?)?;
        denied(wall.writer.apply(engine::command::Command::try_from(founding)?).await, &Cause::of_node(NodeRefusal::FoundingOnUsedWall), "the wall is founded")?;
        // A founding act signed by a key the wall does not hold is not applied: it commits nothing and answers FoundingNotApplied
        // (design.md section 2); nothing is granted.
        let mut bare = World::new();
        let other = lane_of(4).await?;
        let foundation = other.walls.foundation(Clock::System).await?;
        bare.wall = foundation.wall();
        let mut stranger = bare.clone();
        stranger.key = base::id::issue();
        stranger.project = wall.world.project;
        stranger.declaring = wall.world.declaring.clone();
        let carried = stranger.kind_carried()?;
        let founding = stranger.declared_at(Founding::new(stranger.received()?, String::from("founds the wall"), stranger.agent_start()?, &carried)?)?;
        match Box::pin(other.walls.found(foundation, bare.origin_key()?.public(), engine::command::Command::try_from(founding)?)).await {
            Err(Refusal::FoundingNotApplied(_)) => {}
            outcome => return Err(Failure::unequal("a founding act signed by a key the wall does not hold", &"FoundingNotApplied", &outcome.map(|(_writer, done)| done))),
        }
        let kept = outside_count(&other.url, store::transaction::Column::Table).await?;
        if kept != 0 {
            return Err(Failure::unequal("the transactions a refused founding left", &0, &kept));
        }
        // No act is exempt: the first act of another wall, a declaration that is no founding, is refused the same way, since
        // the wall has granted nothing.
        let mut bare = World::new();
        let foundation = other.walls.foundation(Clock::System).await?;
        bare.wall = foundation.wall();
        match Box::pin(other.walls.found(foundation, bare.origin_key()?.public(), bare.bootstrap()?.into())).await {
            Err(Refusal::FoundingNotApplied(_)) => {}
            outcome => return Err(Failure::unequal("the first act of a wall that is not its founding", &"FoundingNotApplied", &outcome.map(|(_writer, done)| done))),
        }
        let kept = outside_count(&other.url, store::transaction::Column::Table).await?;
        if kept != 0 {
            return Err(Failure::unequal("the transactions a refused first act left", &0, &kept));
        }
        Ok(())
    })
}

#[test]
fn immutable_a_revoke_is_a_leave_and_an_act_run_before_it_stays_valid() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let helper = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&helper)?).await, "start the helper")?;
        let start_grant = grant_node(&lane.walls, &wall.writer, Operation::Start).await?;
        ok(wall.writer.apply(wall.world.command("grants start", Vec::new())?.joining(&helper, &start_grant)).await, "grant")?;
        let acting = wall.world.as_agent(&wall.writer, helper.unit()).await?;
        let first = acting.starting()?;
        let done = applied(wall.writer.apply(acting.starts(&first)?).await, "the granted helper starts a unit")?;
        let before = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        ok(wall.writer.apply(wall.world.command("revokes start", Vec::new())?.leaving(&helper, &start_grant)).await, "revoke")?;
        let second = acting.starting()?;
        denied(wall.writer.apply(acting.starts(&second)?).await, &not_granted(), "after the revoke")?;
        let after = act_node(&lane.walls, &wall.writer, done.transaction()).await?;
        if after != before {
            return Err(Failure::unequal("the act run before the revoke", &before, &after));
        }
        let history: Vec<node::change::Change<base::mark::Read>> = rows(&lane.walls, &wall.writer, store::node::change::Column::Table).await?;
        if history.iter().filter(|row| row.node() == start_grant.id()).count() != 3 {
            return Err(Failure::unequal("the grant node's history", &("the founding join", "the grant", "the revoke"), &history));
        }
        Ok(())
    })
}

#[test]
fn enforced_an_agent_holding_only_the_join_grant_does_not_take_another_grant_by_joining_its_node() -> Result<(), Failure> {
    // design.md 4.5: an act needs the grant for the operation it calls, and a grant is not implied by another grant. An agent
    // granted Join alone joins itself to the Declare grant node: whatever refuses it, the join or the declaration after it,
    // the agent must not declare.
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let helper = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&helper)?).await, "start the helper")?;
        let join_grant = grant_node(&lane.walls, &wall.writer, Operation::Join).await?;
        ok(wall.writer.apply(wall.world.command("grants join", Vec::new())?.joining(&helper, &join_grant)).await, "grant join")?;
        let acting = wall.world.as_agent(&wall.writer, helper.unit()).await?;
        denied(wall.writer.apply(acting.bootstrap()?).await, &not_granted(), "declare before the join: only join is granted")?;
        let declare_grant = grant_node(&lane.walls, &wall.writer, Operation::Declare).await?;
        denied(wall.writer.apply(acting.command("takes declare", Vec::new())?.joining(&helper, &declare_grant)).await, &Cause::of_node(NodeRefusal::GrantGivenNotHeld), "join the declare grant node holding only join")?;
        denied(wall.writer.apply(acting.bootstrap()?).await, &not_granted(), "declare after joining the declare grant node")?;
        Ok(())
    })
}

#[test]
fn isolated_a_grant_of_one_wall_gives_nothing_in_another() -> Result<(), Failure> {
    run(async {
        let one = World::new();
        let two = World::new();
        let lane = lane_of(8).await?;
        let first = found(&lane, one, &ALL).await?;
        let second = found(&lane, two, &ALL).await?;
        ok(first.writer.apply(first.world.bootstrap()?).await, "declare on the first wall")?;
        // The first wall's agent acts on the second wall: the second holds no grant for it. It is started under the second wall's
        // Agent kind first, since a key names an agent the wall started (JG438).
        let arrived = engine::command::Starting::of_version_as(&second.world.agent_kind()?, first.agent.unit())?.stating(second.world.active()?).stating(second.world.fact("a name")?);
        ok(second.writer.apply(second.world.starts(&arrived)?).await, "the first wall's agent started under the second wall's Agent kind")?;
        let foreign = second.world.as_agent(&second.writer, first.agent.unit()).await?;
        denied(second.writer.apply(foreign.bootstrap()?).await, &not_granted(), "an agent of another wall")?;
        Ok(())
    })
}

#[test]
fn enforced_a_fact_of_a_node_an_act_begins_needs_the_grant_for_state() -> Result<(), Failure> {
    // design.md 4.5: a node's fact changed after its start needs the grant for State (node_facts.rs); a fact an act states on
    // a node it begins is stated all the same and needs it too. An agent holding Declare and Join begins a node stating an
    // approval: refused; once it holds State, the same act is applied.
    run(async {
        let lane = lane().await?;
        let wall = found(&lane, World::new(), &[Operation::Declare, Operation::Start, Operation::State, Operation::Join, Operation::BeginKey]).await?;
        let approved_by = attribute::issue();
        let approving = FactDeclaration::parse(&approved_by.to_string(), &StatedLimits::yes_no(0, 1))?;
        ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(approving.clone()))).await, "declare a yes or no")?;
        // The node kind describes its state and the approval, the two attributes the node states.
        wall.moves_to_node_kind(&lane, std::slice::from_ref(&approving), &[approved_by]).await?;
        let helper = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&helper)?).await, "start the helper")?;
        for operation in [Operation::Declare, Operation::Join] {
            let grant = grant_node(&lane.walls, &wall.writer, operation).await?;
            ok(wall.writer.apply(wall.world.command("grants", Vec::new())?.joining(&helper, &grant)).await, "grant declare and join")?;
        }
        let acting = wall.world.as_agent(&wall.writer, helper.unit()).await?;
        let approval = || -> Result<Ask, Failure> { Ok(Ask::from(approving.approve(Decision::Approved)?)) };
        let open = || -> Result<Ask, Failure> { Ok(Ask::Fact { attribute: crate::common::AGENT_STATE, value: base::fact::FactValue::text(base::text::parse("open")?)? }) };
        let begins = acting.command("a node with an approval", Vec::new())?;
        let first = Beginning::by(wall.world.wall, begins.transaction(), 0, &helper, record::start::Under::of(crate::common::NODE, 1)?)?.stating(open()?).stating(approval()?);
        denied(wall.writer.apply(begins.beginning(first)).await, &not_granted(), "no grant for State")?;
        let state_grant = grant_node(&lane.walls, &wall.writer, Operation::State).await?;
        ok(wall.writer.apply(wall.world.command("grants state", Vec::new())?.joining(&helper, &state_grant)).await, "grant state")?;
        let begins = acting.command("a node with an approval", Vec::new())?;
        let second = Beginning::by(wall.world.wall, begins.transaction(), 0, &helper, record::start::Under::of(crate::common::NODE, 1)?)?.stating(open()?).stating(approval()?);
        ok(wall.writer.apply(begins.beginning(second)).await, "State and Join held")
    })
}
