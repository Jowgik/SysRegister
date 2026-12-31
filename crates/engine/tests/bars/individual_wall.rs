//! The individual wall (founder, 2026-11-16: "individual wall is more important."; docs/design/individual-wall.md): inside one
//! wall, an agent's own units and nodes are changed only by that agent or by an agent it gave authority to. Every check is
//! named by its bar and asserts the code that refused (`UnitNotYours`, JG325, for a unit; `NodeNotYours`, JG1040, for a node),
//! beside a good case, so a refusal cannot pass for the wrong reason (core-rules.md, bars 5 and 6). The cast: the app's first
//! agent holds every grant and owns the treasury, the seats and the pool; Alice and Bob each own a unit and hold the grants of
//! the primitives; Carol holds the same grants and owns nothing and has no authority. The first agent gave Alice and Bob
//! authority over its pool of seats by an authority node that holds the pool and the two of them.

use crate::agent_grants::{Agent, grant_node, said};
use crate::common::{Failure, Mounting as _, Image, Lane, World, denied, founded, image, ok, one, recorded, rows, run, trigger_of, triggers};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use base::text;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::{Clock, Writer};
use node::link::Beginning;
use node::refusal::Refusal as NodeRefusal;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use std::collections::BTreeMap;
use std::sync::Arc;
use store::record::start::StartColumn;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use transaction::Header;
use transaction::outcome::Outcome as TxOutcome;
pub(crate) use fixture::shared::{not_yours};

/// The grants Alice, Bob and Carol each hold: the primitives of a unit and a node, never founding, declaring or keys.
const HELD: [Operation; 6] = [Operation::Start, Operation::State, Operation::Retract, Operation::Join, Operation::Leave, Operation::Move];

/// The refusal of the individual wall for a node.
fn node_not_yours() -> Cause {
    Cause::of_node(NodeRefusal::NodeNotYours)
}

/// What the tests share of the wall they set up: who the agents are and which units and nodes are whose.
struct Cast {
    alice: Agent,
    bob: Agent,
    carol: Agent,
    /// Alice's unit, which may owe and hold.
    a: Starting,
    /// Bob's unit, which may owe and hold.
    b: Starting,
    /// Bob's unit that may owe and may not hold.
    sink: Starting,
    /// The first agent's three seats, each holding one, none may owe, all members of the pool.
    first: Starting,
    second: Starting,
    third: Starting,
    /// The first agent's pool of seats.
    pool: Beginning,
    /// The first agent's authority node: the pool, Alice and Bob.
    authority: Beginning,
    treasury: Uuid,
}

/// The fact `value` asked of `stance` on `world`'s attribute.
fn fact(world: &World, value: &str, stance: Stance) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(world.attribute, FactValue::text(text::parse(value)?)?, stance))
}

/// The commands that make the cast after the wall's first command and its treasury: each agent started, keyed and granted by
/// the first agent; Alice's and Bob's units started by themselves and given value by the first agent; the seats, the pool and
/// the authority node by the first agent.
async fn cast(world: &World, lane: &Lane, writer: &Writer) -> Result<(Cast, Vec<Command>), Failure> {
    let (alice, bob, carol) = (Agent::new(world, "Alice")?, Agent::new(world, "Bob")?, Agent::new(world, "Carol")?);
    let mut nodes = Vec::new();
    for operation in HELD {
        nodes.push(grant_node(lane, writer, operation).await?);
    }
    let mut script: Vec<Command> = Vec::new();
    for agent in [&alice, &bob, &carol] {
        script.push(world.starts(&agent.unit)?);
        script.push(world.command("an agent's key", Vec::new())?.beginning_key(agent.key_naming(world, agent.id())?.public()));
        let mut grants = world.command("grants an agent the primitives", Vec::new())?;
        for node in &nodes {
            grants = grants.joining(&agent.unit, node);
        }
        script.push(grants);
    }
    let (a, b, sink) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, false))?);
    script.push(alice.command(world, "Alice starts her unit", Vec::new())?.starting(a.clone()));
    script.push(bob.command(world, "Bob starts his unit", Vec::new())?.starting(b.clone()));
    script.push(bob.command(world, "Bob starts his sink", Vec::new())?.starting(sink.clone()));
    script.push(world.change(a.unit(), 5)?);
    script.push(world.change(b.unit(), 5)?);
    let mut seats = Vec::new();
    for _seat in 0_i32..3_i32 {
        let seat = world.valued_starting(World::sides(false, true))?;
        script.push(world.starts(&seat)?);
        script.push(world.change(seat.unit(), 1)?);
        seats.push(seat);
    }
    let [first, second, third] = seats.as_slice() else {
        return Err(Failure::unequal("the count of seats", &3, &seats.len()));
    };
    let begins = world.command("begins the pool of seats", Vec::new())?;
    let pool = Beginning::by(world.wall, begins.transaction(), 0, first, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(second).with(third);
    script.push(begins.beginning(pool.clone()));
    let begins = world.command("begins the authority over the pool", Vec::new())?;
    let authority = Beginning::by(world.wall, begins.transaction(), 0, &pool, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(&alice.unit).with(&bob.unit);
    script.push(begins.beginning(authority.clone()));
    Ok((Cast { alice, bob, carol, a, b, sink, first: first.clone(), second: second.clone(), third: third.clone(), pool, authority, treasury: world.treasury()? }, script))
}

/// Every command of `script` applied, one after the other.
async fn applied_all(writer: &Writer, script: &[Command]) -> Result<(), Failure> {
    for (step, command) in script.iter().enumerate() {
        ok(writer.apply(command.clone()).await, &format!("step {step} of the cast"))?;
    }
    Ok(())
}

/// A wall founded and set up: its world, its lane, its writer and its cast.
async fn scene() -> Result<(World, Lane, Writer, Cast), Failure> {
    let mut world = World::mounting().with_nodes();
    let (lane, writer) = one(&mut world).await?;
    let (cast, script) = cast(&world, &lane, &writer).await?;
    applied_all(&writer, &script).await?;
    Ok((world, lane, writer, cast))
}

/// A path of one from `from` to `to`.
fn one_from(world: &World, from: Uuid, to: Uuid) -> Result<Vec<record::path::Move>, Failure> {
    Ok(vec![world.path(1, from, to)?])
}

#[test]
fn enforced_an_agent_cannot_lower_state_or_retract_a_fact_on_another_agents_unit() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // Alice, holding Move, State and Retract, does each to Bob's unit: each is refused with the code of the individual wall.
        let lowers = cast.alice.command(&world, "lowers Bob's unit", one_from(&world, b, a)?)?;
        denied(writer.apply(lowers).await, &not_yours(), "Alice moves value out of Bob's unit")?;
        let states = cast.alice.command(&world, "states a fact on Bob's unit", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by Alice", Stance::Assert)?));
        denied(writer.apply(states).await, &not_yours(), "Alice states a fact on Bob's unit")?;
        let retracts = cast.alice.command(&world, "retracts a fact of Bob's unit", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "a name", Stance::Retract)?));
        denied(writer.apply(retracts).await, &not_yours(), "Alice retracts the fact Bob's unit states")?;
        // The same three acts on Alice's own unit apply, so the refusals are not for a missing grant or a bad fact.
        ok(writer.apply(cast.alice.command(&world, "lowers her own unit", one_from(&world, a, b)?)?).await, "Alice moves value out of her own unit")?;
        ok(writer.apply(cast.alice.command(&world, "states a fact on her unit", Vec::new())?.changing(Changing::new(a).stating(fact(&world, "renamed by Alice", Stance::Assert)?))).await, "Alice states a fact on her own unit")?;
        ok(writer.apply(cast.alice.command(&world, "retracts a fact of her unit", Vec::new())?.changing(Changing::new(a).stating(fact(&world, "renamed by Alice", Stance::Retract)?))).await, "Alice retracts a fact of her own unit")?;
        // The refusals changed nothing of Bob's: he still states and retracts on it.
        ok(writer.apply(cast.bob.command(&world, "states a fact", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by Bob", Stance::Assert)?))).await, "Bob states a fact on his unit after the refusals")
    })
}

#[test]
fn enforced_an_agent_changes_its_own_units() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer, cast) = scene().await?;
        let b = cast.b.unit();
        ok(writer.apply(cast.bob.command(&world, "states a fact on his unit", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by Bob", Stance::Assert)?))).await, "Bob states a fact on his own unit")?;
        ok(writer.apply(cast.bob.command(&world, "retracts a fact of his unit", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by Bob", Stance::Retract)?))).await, "Bob retracts a fact of his own unit")?;
        ok(writer.apply(cast.bob.command(&world, "moves value out of his unit", one_from(&world, b, cast.treasury)?)?).await, "Bob moves value out of his own unit")?;
        // A unit Bob starts in the same act is his own at once: the act that starts it owns it, and a path out of it is not a stranger's.
        ok(writer.apply(cast.bob.command(&world, "starts a second unit", Vec::new())?.starting(world.valued_starting(World::sides(true, true))?)).await, "Bob starts a unit")
    })
}

#[test]
fn enforced_a_shared_pool_is_taken_from_only_under_its_owners_authority_and_the_last_seat_goes_to_one() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // Carol holds Move and has no authority from the pool's owner: every seat of the pool is closed to her.
        let carol_takes = cast.carol.command(&world, "takes a seat", one_from(&world, cast.first.unit(), world.treasury()?)?)?;
        denied(writer.apply(carol_takes).await, &not_yours(), "Carol takes a seat of the pool with no authority")?;
        // Twenty rounds: the first agent adds a seat holding one to the pool; Alice and Bob race for it at once, each under the
        // authority the pool's owner gave; exactly one applies and the other is refused for the seat it no longer holds.
        for round in 0_i32..20_i32 {
            let seat = world.valued_starting(World::sides(false, true))?;
            ok(writer.apply(world.starts(&seat)?).await, "a seat started")?;
            ok(writer.apply(world.change(seat.unit(), 1)?).await, "a seat holds one")?;
            ok(writer.apply(world.command("adds the seat to the pool", Vec::new())?.joining(&seat, &cast.pool)).await, "a seat joins the pool")?;
            let gate = Arc::new(Barrier::new(2));
            let mut handles: Vec<JoinHandle<Result<Result<Outcome, Refusal>, Failure>>> = Vec::new();
            for (agent, to) in [(cast.alice.clone(), a), (cast.bob.clone(), b)] {
                let (world, writer, gate, from) = (world.clone(), writer.clone(), Arc::clone(&gate), seat.unit());
                handles.push(tokio::spawn(async move {
                    let command = agent.command(&world, "takes the seat", vec![world.path(1, from, to)?])?;
                    let _leader = gate.wait().await;
                    Ok(writer.apply(command).await)
                }));
            }
            let mut applied = 0_i32;
            let mut lost = 0_i32;
            for handle in handles {
                match handle.await?? {
                    Ok(Outcome::Applied(_)) => applied += 1_i32,
                    Ok(Outcome::Refused(done)) if done.cause() == Cause::of_record(RecordRefusal::HoldingBelowZero) => lost += 1_i32,
                    Ok(Outcome::Repeated(done)) if done.cause() == Cause::of_record(RecordRefusal::HoldingBelowZero) => lost += 1_i32,
                    other => return Err(Failure::unequal("a take of the last seat", "applied or refused HoldingBelowZero", &other).within(&("round", round))),
                }
            }
            if (applied, lost) != (1_i32, 1_i32) {
                return Err(Failure::unequal("the takes of the last seat applied and lost", &(1, 1), &(applied, lost)).within(&("round", round)));
            }
        }
        support::say!("3 twenty rounds for the last seat: one winner each round, the other refused for the empty seat; Carol refused for no authority");
        Ok(())
    })
}

#[test]
fn enforced_a_revoked_authority_refuses_the_next_take_and_the_acts_before_it_stay_valid() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        let (first, second, third) = (&cast.first, &cast.second, &cast.third);
        let before = match writer.apply(cast.alice.command(&world, "takes a seat", one_from(&world, first.unit(), a)?)?).await {
            Ok(Outcome::Applied(done)) => done,
            other => return Err(Failure::unequal("Alice takes a seat under authority", "applied", &other)),
        };
        // The owner takes Alice out of the authority node: a leave, a row of its own, which leaves every earlier act as it was.
        ok(writer.apply(world.command("takes Alice's authority back", Vec::new())?.leaving(&cast.alice.unit, &cast.authority)).await, "Alice's authority taken back")?;
        denied(writer.apply(cast.alice.command(&world, "takes a seat", one_from(&world, second.unit(), a)?)?).await, &not_yours(), "Alice takes a seat after her authority is taken back")?;
        // Bob's authority is his own: the revoke named Alice only.
        ok(writer.apply(cast.bob.command(&world, "takes a seat", one_from(&world, second.unit(), b)?)?).await, "Bob takes a seat after Alice's authority is taken back")?;
        // The act before the revoke is still the applied act it was, by the agent it named.
        let headers: Vec<Header<Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let held = headers.iter().find(|header| header.id() == before.transaction()).ok_or_else(|| Failure::missing("transaction of Alice's act before the revoke", &before.transaction()))?;
        if !matches!(held.outcome(), TxOutcome::Applied) {
            return Err(Failure::unequal("Alice's act before the revoke", "applied", &held.outcome()));
        }
        let all = triggers(&lane.walls, &writer).await?;
        let trigger = trigger_of(&lane.walls, &writer, before.transaction()).await?;
        let agent = all.iter().find(|held| held.id() == trigger).map(trigger::Trigger::agent);
        if agent != Some(cast.alice.id()) {
            return Err(Failure::unequal("the agent Alice's act before the revoke names", &Some(cast.alice.id()), &agent));
        }
        // The owner takes the pool out of the authority node: now Bob's take is refused as well.
        ok(writer.apply(world.command("takes the pool's authority back", Vec::new())?.leaving(&cast.pool, &cast.authority)).await, "the pool's authority taken back")?;
        denied(writer.apply(cast.bob.command(&world, "takes a seat", one_from(&world, third.unit(), b)?)?).await, &not_yours(), "Bob takes a seat after the pool left the authority node")?;
        // Authority given again is authority again: the owner joins Alice back and the pool back, and the take applies.
        ok(writer.apply(world.command("gives the authority again", Vec::new())?.joining(&cast.pool, &cast.authority).joining(&cast.alice.unit, &cast.authority)).await, "the authority given again")?;
        ok(writer.apply(cast.alice.command(&world, "takes a seat", one_from(&world, third.unit(), a)?)?).await, "Alice takes a seat once the authority is given again")
    })
}

#[test]
fn correct_raising_another_agents_unit_needs_no_authority_and_lowering_it_by_a_negative_amount_does() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer, cast) = scene().await?;
        let (a, b, sink) = (cast.a.unit(), cast.b.unit(), cast.sink.unit());
        // Raising: Alice pays into Bob's unit, and the first agent pays into both; neither needs the owner's authority.
        ok(writer.apply(cast.alice.command(&world, "pays Bob", one_from(&world, a, b)?)?).await, "Alice pays into Bob's unit")?;
        ok(writer.apply(world.change(b, 1)?).await, "the first agent pays into Bob's unit")?;
        // A path with a negative amount lowers the unit it reaches: the same act that "pays" lowers Bob's unit, and is refused.
        let takes = cast.alice.command(&world, "pays a negative amount", vec![world.path(-1, a, b)?])?;
        denied(writer.apply(takes).await, &not_yours(), "Alice's negative amount lowers Bob's unit")?;
        // What protects the target of a raise is its own sides: Bob's sink may not hold, so a payment into it is refused for that.
        denied(writer.apply(cast.alice.command(&world, "pays Bob's sink", one_from(&world, a, sink)?)?).await, &Cause::of_record(RecordRefusal::HoldingAboveZero), "Alice pays into a unit that may not hold")
    })
}

#[test]
fn enforced_the_founding_agent_has_no_override_over_the_units_and_nodes_of_other_agents() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // The first agent holds every grant. It owns what it started: the treasury, the seats, the pool, the authority node.
        ok(writer.apply(world.command("moves value out of its own seat", one_from(&world, cast.first.unit(), cast.treasury)?)?).await, "the first agent moves value out of its own seat")?;
        // It does not own Alice's unit: lowering it, restating it and putting it in a node of the first agent's are the acts of its
        // owner, and the first agent's grants do not reach them.
        denied(writer.apply(world.command("moves value out of Alice's unit", one_from(&world, a, cast.treasury)?)?).await, &not_yours(), "the first agent lowers Alice's unit")?;
        let states = world.command("states a fact on Bob's unit", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by the first agent", Stance::Assert)?));
        denied(writer.apply(states).await, &not_yours(), "the first agent states a fact on Bob's unit")?;
        // A node of Alice's is Alice's: the first agent cannot join into it or state on it.
        let begins = cast.alice.command(&world, "Alice begins a node", Vec::new())?;
        let alices = Beginning::by(world.wall, begins.transaction(), 0, &cast.a, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(alices.clone())).await, "Alice begins a node")?;
        denied(writer.apply(world.command("joins a seat to Alice's node", Vec::new())?.joining(&cast.second, &alices)).await, &node_not_yours(), "the first agent joins a member to Alice's node")?;
        let node_states = world.command("states a fact on Alice's node", Vec::new())?.changing(Changing::node(alices.id()).stating(fact(&world, "a ward", Stance::Assert)?));
        denied(writer.apply(node_states).await, &node_not_yours(), "the first agent states a fact on Alice's node")?;
        // What the first agent keeps is what it owns: the grant nodes it began are its own, so it still gives and takes back grants.
        let moving = grant_node(&lane, &writer, Operation::Move).await?;
        ok(writer.apply(world.command("takes Carol's Move back", Vec::new())?.leaving(&cast.carol.unit, &moving)).await, "the first agent takes a grant back from the node it began")
    })
}

#[test]
fn enforced_a_stolen_key_gives_what_its_agent_holds_and_a_forged_agent_gives_nothing() -> Result<(), Failure> {
    run(async {
        let (world, _lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // A thief with Alice's key is Alice: it takes from the pool under Alice's authority, as Alice does today, and it cannot
        // lower Bob's unit, as Alice cannot.
        let thief = cast.alice.clone();
        ok(writer.apply(thief.command(&world, "the thief takes a seat as Alice", one_from(&world, cast.first.unit(), a)?)?).await, "the key of Alice takes a seat under Alice's authority")?;
        denied(writer.apply(thief.command(&world, "the thief lowers Bob's unit", one_from(&world, b, a)?)?).await, &not_yours(), "the key of Alice lowers Bob's unit")?;
        // A forged agent: Carol's key naming Alice, naming the first agent, naming no agent of the wall. None is a proven trigger,
        // so none reaches the individual wall, and none applies.
        for (what, named) in [("Alice", cast.alice.id()), ("the first agent", world.agent), ("a stranger", base::id::issue())] {
            let mut naming = world.clone();
            naming.agent = named;
            let forged = Command::new(naming.received_with(cast.carol.key_naming(&world, named)?)?, String::from("forges an agent"), one_from(&world, cast.second.unit(), cast.carol.id())?)?;
            let got = writer.apply(forged).await;
            support::say!("7 Carol's key naming {what}: {}", said(&got));
            if !matches!(got, Ok(Outcome::Unproven(_))) {
                return Err(Failure::unequal("a command of Carol's key naming another agent", "unproven", &got).within(what));
            }
        }
        Ok(())
    })
}

/// The agent of the trigger the transaction `tx` was made under, as the record holds it.
async fn agent_of(lane: &Lane, writer: &Writer, tx: Uuid) -> Result<Uuid, Failure> {
    let trigger = trigger_of(&lane.walls, writer, tx).await?;
    triggers(&lane.walls, writer).await?.iter().find(|held| held.id() == trigger).map(trigger::Trigger::agent).ok_or_else(|| Failure::missing("trigger row of the transaction", &tx))
}

#[test]
fn audited_the_owner_of_a_unit_is_the_agent_of_the_act_that_started_it_and_each_act_names_its_agent() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // Who owns what, read the way the record gives it: a unit's start names its transaction, which names its trigger,
        // which names the agent. Nothing else stores an owner.
        let starts: Vec<Start<base::mark::Read>> = rows(&lane.walls, &writer, StartColumn::Table).await?;
        let mut owners: BTreeMap<Uuid, Uuid> = BTreeMap::new();
        for start in &starts {
            let _owner = owners.insert(start.unit(), agent_of(&lane, &writer, start.tx()).await?);
        }
        let mut wanted: Vec<(&str, Uuid, Uuid)> = vec![("Alice's unit", a, cast.alice.id()), ("Bob's unit", b, cast.bob.id()), ("Bob's sink", cast.sink.unit(), cast.bob.id()), ("the treasury", cast.treasury, world.agent)];
        wanted.extend([&cast.first, &cast.second, &cast.third].map(|seat| ("a seat", seat.unit(), world.agent)));
        wanted.extend([("Alice's agent unit", cast.alice.id(), world.agent), ("Carol's agent unit", cast.carol.id(), world.agent)]);
        for (what, unit, owner) in wanted {
            if owners.get(&unit) != Some(&owner) {
                return Err(Failure::unequal("the owner of a unit", &Some(&owner), &owners.get(&unit)).within(what));
            }
        }
        // Each act, applied or refused, names the agent that signed it.
        let applied = match writer.apply(cast.bob.command(&world, "states a fact", Vec::new())?.changing(Changing::new(b).stating(fact(&world, "renamed by Bob", Stance::Assert)?))).await {
            Ok(Outcome::Applied(done)) => done.transaction(),
            other => return Err(Failure::unequal("Bob's own act", "applied", &other)),
        };
        let refused = match writer.apply(cast.carol.command(&world, "lowers Alice's unit", one_from(&world, a, cast.carol.id())?)?).await {
            Ok(Outcome::Refused(done)) if done.cause() == not_yours() => done.transaction(),
            other => return Err(Failure::unrefused(&not_yours(), &other).within("Carol's act on Alice's unit")),
        };
        for (what, tx, agent) in [("Bob's applied act", applied, cast.bob.id()), ("Carol's refused act", refused, cast.carol.id())] {
            let named = agent_of(&lane, &writer, tx).await?;
            if named != agent {
                return Err(Failure::unequal("the agent an act names", &agent, &named).within(what));
            }
        }
        support::say!("8 each unit's owner is the agent of its start's trigger; the applied act and the refusal each name the agent that signed them");
        Ok(())
    })
}

#[test]
fn deterministic_a_wall_reopened_decides_by_the_owners_its_rows_hold() -> Result<(), Failure> {
    run(async {
        let (world, lane, writer, cast) = scene().await?;
        let (a, b) = (cast.a.unit(), cast.b.unit());
        // Alice's authority, taken back, stays taken back: the acts below make the memberships and the owners a new engine reads.
        ok(writer.apply(cast.alice.command(&world, "takes a seat", one_from(&world, cast.first.unit(), a)?)?).await, "Alice takes a seat under authority")?;
        ok(writer.apply(world.command("takes Alice's authority back", Vec::new())?.leaving(&cast.alice.unit, &cast.authority)).await, "Alice's authority taken back")?;
        let header = recorded(&lane.walls, &writer).await?;
        let service: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
        let second = engine::walls::Walls::connect(&lane.url, 4, service, crate::common::unsigned()).await?;
        let reopened = second.open(&header, Clock::System).await?;
        // The reopened engine holds no owner but what it reads from the rows: it decides as the first did.
        denied(reopened.apply(cast.alice.command(&world, "lowers Bob's unit", one_from(&world, b, a)?)?).await, &not_yours(), "the reopened wall: Alice lowers Bob's unit")?;
        denied(reopened.apply(cast.alice.command(&world, "takes a seat", one_from(&world, cast.second.unit(), a)?)?).await, &not_yours(), "the reopened wall: Alice takes a seat after her authority was taken back")?;
        ok(reopened.apply(cast.bob.command(&world, "takes a seat", one_from(&world, cast.second.unit(), b)?)?).await, "the reopened wall: Bob takes a seat under his authority")?;
        ok(reopened.apply(cast.bob.command(&world, "lowers his own unit", one_from(&world, b, cast.treasury)?)?).await, "the reopened wall: Bob lowers his own unit")
    })
}

/// The commands of the whole story, after the wall's first command and its treasury, whose order matters: grants, authority,
/// owner refusals, a revoke, and the takes before and after it.
fn story(world: &World, cast: &Cast, setup: Vec<Command>) -> Result<Vec<Command>, Failure> {
    let (a, b) = (cast.a.unit(), cast.b.unit());
    let mut list = setup;
    list.extend([
        cast.alice.command(world, "takes a seat", one_from(world, cast.first.unit(), a)?)?,
        cast.alice.command(world, "lowers Bob's unit", one_from(world, b, a)?)?,
        cast.bob.command(world, "states a fact", Vec::new())?.changing(Changing::new(b).stating(fact(world, "renamed by Bob", Stance::Assert)?)),
        cast.carol.command(world, "lowers Alice's unit", one_from(world, a, cast.carol.id())?)?,
        world.command("moves value out of Alice's unit", one_from(world, a, cast.treasury)?)?,
        world.command("takes Alice's authority back", Vec::new())?.leaving(&cast.alice.unit, &cast.authority),
        cast.alice.command(world, "takes a seat", one_from(world, cast.second.unit(), a)?)?,
        cast.bob.command(world, "takes a seat", one_from(world, cast.second.unit(), b)?)?,
        cast.alice.command(world, "pays Bob", one_from(world, a, b)?)?,
    ]);
    Ok(list)
}

async fn run_by(lane: &Lane, writer: &Writer, commands: &[Command]) -> Result<(Vec<Outcome>, Image), Failure> {
    let mut outcomes = Vec::new();
    for command in commands {
        outcomes.push(writer.apply(command.clone()).await?);
    }
    let rows = image(&lane.walls, writer).await?;
    Ok((outcomes, rows))
}

#[test]
fn deterministic_the_owner_decisions_replay_the_same_and_another_order_gives_other_rows() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = founded(&mut world, Clock::System).await?;
        let (cast, setup) = cast(&world, &lane, &writer).await?;
        let mut commands: Vec<Command> = vec![world.bootstrap()?.into()];
        commands.extend(world.moves_to_valued_kinds().await?);
        commands.push(world.opens_treasury()?);
        commands.extend(story(&world, &cast, setup)?);
        let (first_outcomes, first) = run_by(&lane, &writer, &commands).await?;
        let by = recorded(&lane.walls, &writer).await?;
        let mut all = vec![world.founded()?];
        all.extend(first_outcomes.clone());
        let replay = |times: Vec<Outcome>, order: Vec<Command>| {
            let (lane, world, by) = (&lane, &world, &by);
            async move {
                let second = lane.sharing().await?;
                let writer = second.refound(world, by, Clock::Replay(times)).await?;
                run_by(&second, &writer, &order).await
            }
        };
        // The same commands in the same order on a second database: the same outcomes, the same rows and the same leaves.
        let (second_outcomes, second) = replay(all.clone(), commands.clone()).await?;
        if first_outcomes != second_outcomes {
            return Err(Failure::unequal("the answers of a second database", &first_outcomes, &second_outcomes));
        }
        if first != second {
            return Err(Failure::unequal("the rows and leaves a second database holds", &first, &second));
        }
        let wall = all.iter().filter(|outcome| matches!(outcome, Outcome::Refused(done) if done.cause() == not_yours()) || matches!(outcome, Outcome::Repeated(done) if done.cause() == not_yours())).count();
        let applied = all.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
        if wall < 4 || applied < 20 {
            return Err(Failure::unequal("the acts of the story applied and those the individual wall refused, at least, so it exercises both sides", &(20, 4), &(applied, wall)));
        }
        // The same commands in the reverse order (the first two kept first): the take after the revoke comes before it, so the
        // rows and the outcomes differ, and the test can see order.
        let Some((head, rest)) = commands.split_at_checked(2) else {
            return Err(Failure::missing("first two commands", "the story"));
        };
        let mut reversed = rest.to_vec();
        reversed.reverse();
        let mut order = head.to_vec();
        order.extend(reversed);
        let (backwards, other) = replay(all, order).await?;
        if other != first || backwards != first_outcomes {
            Ok(())
        } else {
            Err(Failure::unequal("the outcomes and rows of the reverse order, so the test sees order", "others than the forward order's", &(&backwards, &other)))
        }
    })
}
