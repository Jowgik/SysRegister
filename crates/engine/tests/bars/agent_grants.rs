//! Agent grants with separate agents (founder, 2026-11-16: "test the agent grants with separate agents"). The app's first
//! agent holds every grant (the founding act); Alice and Bob are agents of their own holding Start and Move; an AI agent
//! holds State only; a reader holds none. Each signs with a key of its own that names it (design.md E1). The seat the agents
//! claim is the first agent's, in a pool the first agent gave them authority over (the individual wall,
//! docs/design/individual-wall.md). The test claims one seat, has each agent call what it holds and what it does not, takes
//! a seat that is not the taker's own (refused: the individual wall), revokes a grant, forges an agent, and reads back who
//! did each act (design.md 4.5, E2: "A grant names an operation at a level. An act needs the grant for the operation
//! called"). Each step prints what it measured.

use crate::common::{Failure, Mounting as _, Lane, World, denied, ok, one, rows, run, trigger_of, triggers};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::text;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::command::NewGrant;
use engine::grant::Row as GrantRow;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::Writer;
use node::Header as NodeHeader;
use node::link::Beginning;
use node::refusal::Refusal as NodeRefusal;
use record::fact::Stance;
use record::path::Move;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeMap;
use std::sync::Arc;
use store::grant::Column as GrantColumn;
use store::node::Column as NodeColumn;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use trigger::key::{KeyNamed, OriginKey};

/// An agent of the wall: its unit, its name, and the id and secret of its own key, which names it.
#[derive(Debug, Clone)]
pub(crate) struct Agent {
    pub(crate) name: &'static str,
    pub(crate) unit: Starting,
    key: Uuid,
    secret: Vec<u8>,
}

impl Agent {
    pub(crate) fn new(world: &World, name: &'static str) -> Result<Self, Failure> {
        Ok(Self {
            name,
            unit: world.starting()?,
            key: id::issue(),
            secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect(),
        })
    }

    pub(crate) fn id(&self) -> Uuid {
        self.unit.unit()
    }

    /// This agent's key, naming `agent`: itself, or, in a forgery, another.
    pub(crate) fn key_naming(&self, world: &World, agent: Uuid) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => self.key, KeyNamed::Agent => agent }, &self.secret)?)
    }

    /// A command signed by this agent's key, naming this agent.
    pub(crate) fn command(&self, world: &World, reason: &str, moves: Vec<Move>) -> Result<Command, Failure> {
        let mut acting = world.clone();
        acting.agent = self.id();
        Ok(Command::new(acting.received_with(self.key_naming(world, self.id())?)?, String::from(reason), moves)?)
    }
}

/// What came of a call, in a word: applied, or the cause it was refused by.
pub(crate) fn said(got: &Result<Outcome, Refusal>) -> String {
    match got {
        Ok(Outcome::Applied(_)) => String::from("applied"),
        Ok(Outcome::Refused(done)) => format!("refused, {:?}", done.cause()),
        Ok(Outcome::Repeated(done)) => format!("refused as a repeat, {:?}", done.cause()),
        Ok(Outcome::Unproven(refusal)) => format!("unproven, {refusal:?}"),
        Err(refusal) => format!("error, {refusal:?}"),
    }
}

pub(crate) fn is_not_granted(got: &Result<Outcome, Refusal>) -> bool {
    match got {
        Ok(Outcome::Refused(done)) => done.cause() == Cause::of_node(NodeRefusal::NotGranted),
        Ok(Outcome::Repeated(done)) => done.cause() == Cause::of_node(NodeRefusal::NotGranted),
        Ok(Outcome::Applied(_) | Outcome::Unproven(_)) | Err(_) => false,
    }
}

/// One agent's claim and what came of it.
#[derive(Debug)]
struct Claimed {
    name: &'static str,
    got: Result<Outcome, Refusal>,
}

/// 5. A forgery: Bob's key, naming Alice as the agent, over a claim of `claim`; it is never applied.
async fn forged_refused(world: &World, writer: &Writer, alice: &Agent, bob: &Agent, claim: Move) -> Result<(), Failure> {
    let mut as_alice = world.clone();
    as_alice.agent = alice.id();
    let forged = Command::new(as_alice.received_with(bob.key_naming(world, alice.id())?)?, String::from("claims as Alice"), vec![claim])?;
    let got = writer.apply(forged).await;
    support::say!("5 Bob signs a claim naming Alice: {}", said(&got));
    if matches!(got, Ok(Outcome::Applied(_))) {
        return Err(Failure::unequal("a command signed with Bob's key naming Alice", "not applied", &got));
    }
    Ok(())
}

/// Says who did each applied act of `acts`: the agent its trigger names, by its name in `names`.
async fn agents_said(lane: &Lane, writer: &Writer, names: &BTreeMap<Uuid, &str>, acts: [(&str, Option<&Result<Outcome, Refusal>>); 2]) -> Result<(), Failure> {
    let all = triggers(&lane.walls, writer).await?;
    for (what, got) in acts {
        let Some(Ok(Outcome::Applied(done))) = got else {
            continue;
        };
        let trigger = trigger_of(&lane.walls, writer, done.transaction()).await?;
        let agent = all.iter().find(|held| held.id() == trigger).map(trigger::Trigger::agent).ok_or_else(|| Failure::missing("trigger of the act", &trigger))?;
        support::say!("7 {what}: done by {}", names.get(&agent).copied().ok_or_else(|| Failure::missing("name of the agent", &agent))?);
    }
    Ok(())
}

#[test]
fn enforced_separate_agents_each_call_only_what_they_hold_and_every_act_names_its_agent() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let note_attribute = world.attribute;

        // 1. The agents: started, granted, and each given a key of its own by the first agent.
        let alice = Agent::new(&world, "Alice")?;
        let bob = Agent::new(&world, "Bob")?;
        let ai = Agent::new(&world, "the AI agent")?;
        let reader = Agent::new(&world, "the reader")?;
        let starting = grant_node(&lane, &writer, Operation::Start).await?;
        let moving = grant_node(&lane, &writer, Operation::Move).await?;
        let state_grant = grant_node(&lane, &writer, Operation::State).await?;
        for agent in [&alice, &bob, &ai, &reader] {
            ok(writer.apply(world.starts(&agent.unit)?).await, "an agent started")?;
            ok(writer.apply(world.command("an agent's key", Vec::new())?.beginning_key(agent.key_naming(&world, agent.id())?.public())).await, "an agent's key begun")?;
        }
        ok(writer.apply(world.command("grants Alice Start", Vec::new())?.joining(&alice.unit, &starting)).await, "Alice granted Start")?;
        ok(writer.apply(world.command("grants Alice Move", Vec::new())?.joining(&alice.unit, &moving)).await, "Alice granted Move")?;
        ok(writer.apply(world.command("grants Bob Start", Vec::new())?.joining(&bob.unit, &starting)).await, "Bob granted Start")?;
        ok(writer.apply(world.command("grants Bob Move", Vec::new())?.joining(&bob.unit, &moving)).await, "Bob granted Move")?;
        ok(writer.apply(world.command("grants the AI agent State", Vec::new())?.joining(&ai.unit, &state_grant)).await, "the AI agent granted State")?;
        support::say!("1 four agents, each with its own key: Alice and Bob hold Start and Move, the AI agent holds State, the reader holds nothing");

        // 2. The first agent starts seat R1 holding one and the pool of seats, then gives Alice, Bob and the AI agent authority over
        // the pool: an authority node, begun by the first agent, that holds the pool and the three agents. Alice and Bob each start
        // their own seats.
        let r1_start = world.valued_starting(World::sides(false, true))?;
        let r1 = r1_start.unit();
        ok(writer.apply(world.starts(&r1_start)?).await, "seat R1 started")?;
        ok(writer.apply(world.change(r1, 1)?).await, "seat R1 holds one")?;
        let begins = world.command("begins the pool of seats", Vec::new())?;
        let pool = Beginning::by(world.wall, begins.transaction(), 0, &r1_start, crate::common::node_under()?)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(pool.clone())).await, "the pool begun")?;
        let begins = world.command("begins the authority over the pool", Vec::new())?;
        let authority = Beginning::by(world.wall, begins.transaction(), 0, &pool, crate::common::node_under()?)?.stating(crate::common::node_open()?).with(&alice.unit).with(&bob.unit).with(&ai.unit);
        ok(writer.apply(begins.beginning(authority)).await, "the authority node begun with the pool and the three agents")?;
        let mut seats: BTreeMap<&str, Uuid> = BTreeMap::new();
        for agent in [&alice, &bob] {
            let own = world.valued_starting(World::sides(false, true))?;
            ok(writer.apply(agent.command(&world, "starts its own seats", Vec::new())?.starting(own.clone())).await, "an agent starts its own seats")?;
            let _first = seats.insert(agent.name, own.unit());
        }
        let alice_seats = *seats.get("Alice").ok_or_else(|| Failure::missing("seats of Alice", &seats))?;
        let bob_seats = *seats.get("Bob").ok_or_else(|| Failure::missing("seats of Bob", &seats))?;

        // 3. Alice and Bob claim R1 at once, each signing as itself.
        let gate = Arc::new(Barrier::new(2));
        let mut handles: Vec<JoinHandle<Result<Claimed, Failure>>> = Vec::new();
        for (agent, to) in [(alice.clone(), alice_seats), (bob.clone(), bob_seats)] {
            let (world, writer, gate) = (world.clone(), writer.clone(), Arc::clone(&gate));
            handles.push(tokio::spawn(async move {
                let command = agent.command(&world, "claims seat R1", vec![world.path(1, r1, to)?])?;
                let _leader = gate.wait().await;
                Ok(Claimed { name: agent.name, got: writer.apply(command).await })
            }));
        }
        let mut won: Option<Claimed> = None;
        for handle in handles {
            let claimed = handle.await??;
            support::say!("3 {} claims R1: {}", claimed.name, said(&claimed.got));
            if matches!(claimed.got, Ok(Outcome::Applied(_))) {
                won = Some(claimed);
            }
        }
        let won = won.ok_or_else(|| Failure::missing("claim applied", "the agents' claims of seat R1"))?;
        let winner = won.name;

        // 4. Each agent calls what it holds and what it does not.
        let note = |value: &str| -> Result<FactAsk, Failure> { Ok(FactAsk::new(note_attribute, FactValue::text(text::parse(value)?)?, Stance::Assert)) };
        let ai_claims = writer.apply(ai.command(&world, "claims seat R1", vec![world.path(1, r1, alice_seats)?])?).await;
        let ai_notes = writer.apply(ai.command(&world, "notes the seat", Vec::new())?.changing(Changing::new(r1).stating(note("checked by the AI agent")?))).await;
        let ai_starts = writer.apply(ai.command(&world, "starts a seat", Vec::new())?.starting(world.valued_starting(World::sides(false, true))?)).await;
        let reader_notes = writer.apply(reader.command(&world, "notes the seat", Vec::new())?.changing(Changing::new(r1).stating(note("a reader's note")?))).await;
        let (taker, taken_from, taken_to) = if winner == "Alice" { (&bob, alice_seats, bob_seats) } else { (&alice, bob_seats, alice_seats) };
        let seizing = writer.apply(taker.command(&world, "moves the winner's seat to itself", vec![world.path(1, taken_from, taken_to)?])?).await;
        for (what, got, wanted) in [
            ("the AI agent claims R1 (Move, not held)", &ai_claims, "not granted"),
            ("the AI agent notes R1 (State, held; R1 is in the pool it has authority over)", &ai_notes, "applied"),
            ("the AI agent starts a seat (Start, not held)", &ai_starts, "not granted"),
            ("the reader notes R1 (State, not held)", &reader_notes, "not granted"),
        ] {
            let met = match wanted {
                "applied" => matches!(got, Ok(Outcome::Applied(_))),
                _not_granted => is_not_granted(got),
            };
            support::say!("4 {what}: {}", said(got));
            if !met {
                return Err(Failure::unequal("what came of an agent's act", wanted, got).within(what));
            }
        }
        // The case the founder's finding turned on: the taker holds Move, and the winner's seat is the winner's own. It is refused,
        // with the code of the individual wall.
        support::say!("4 {} moves the winner's seat to itself (Move, held; the seat is not its own): {}", taker.name, said(&seizing));
        denied(seizing, &Cause::of_record(RecordRefusal::UnitNotYours), "the taker moves the winner's own seat to itself")?;

        forged_refused(&world, &writer, &alice, &bob, world.path(1, r1, bob_seats)?).await?;

        // 6. Alice's Move is revoked; her next move is refused, and her earlier act stays.
        ok(writer.apply(world.command("revokes Alice's Move", Vec::new())?.leaving(&alice.unit, &moving)).await, "Alice's Move revoked")?;
        let after = writer.apply(alice.command(&world, "moves after the revoke", vec![world.path(1, r1, alice_seats)?])?).await;
        support::say!("6 Alice moves after her Move is revoked: {}", said(&after));
        if !is_not_granted(&after) {
            return Err(Failure::unrefused(&NodeRefusal::NotGranted, &after).within("Alice's move after the revoke"));
        }

        // 7. Who did each applied act: the agent the act's trigger names.
        let names: BTreeMap<Uuid, &str> = [(world.agent, "the first agent"), (alice.id(), alice.name), (bob.id(), bob.name), (ai.id(), ai.name), (reader.id(), reader.name)].into_iter().collect();
        agents_said(&lane, &writer, &names, [("the claim that won", Some(&won.got)), ("the AI agent's note", Some(&ai_notes))]).await
    })
}

/// A key of an agent that is not yet begun: its id and secret, naming the agent it signs for. A second key begins once the
/// first is ended, and the agent's grants are the agent's, held by it and never by a key (founder-rulings.md#identity-agent-permission,
/// the 2026-11-27 Supabase key model line: "we take supbase key model"; crates/front/src/keys.rs).
#[derive(Debug, Clone)]
struct KeyPair {
    key: Uuid,
    secret: Vec<u8>,
}

impl KeyPair {
    fn drawn() -> Self {
        Self { key: id::issue(), secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect() }
    }

    fn naming(&self, world: &World, agent: Uuid) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => self.key, KeyNamed::Agent => agent }, &self.secret)?)
    }
}

#[test]
fn enforced_a_grant_survives_its_agents_key_rotating_and_an_agent_holding_none_stays_refused() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let alice = Agent::new(&world, "Alice")?;
        let reader = Agent::new(&world, "the reader")?;
        let starting = grant_node(&lane, &writer, Operation::Start).await?;

        // Both agents are started and each given a first key of its own, naming it.
        for agent in [&alice, &reader] {
            ok(writer.apply(world.starts(&agent.unit)?).await, "an agent started")?;
            ok(writer.apply(world.command("an agent's first key", Vec::new())?.beginning_key(agent.key_naming(&world, agent.id())?.public())).await, "an agent's first key begun")?;
        }
        // Alice holds Start; the reader holds nothing. The grant is made before any rotation.
        ok(writer.apply(world.command("grants Alice Start", Vec::new())?.joining(&alice.unit, &starting)).await, "Alice granted Start before the rotation")?;

        // Each agent's first key is ended and a new key begun, both naming the same agent: a rotation, with the grant where it
        // was. The first agent signs the two key acts, holding BeginKey and EndKey from its founding.
        for (agent, granted) in [(&alice, true), (&reader, false)] {
            let next = KeyPair::drawn();
            ok(writer.apply(world.command("ends the agent's first key", Vec::new())?.ending_key(agent.key)).await, "an agent's first key ended")?;
            ok(writer.apply(world.command("begins the agent's new key", Vec::new())?.beginning_key(next.naming(&world, agent.id())?.public())).await, "an agent's new key begun")?;
            // The new key signs as the agent it names.
            let mut acting = world.clone();
            acting.agent = agent.id();
            let command = Command::new(acting.received_with(next.naming(&world, agent.id())?)?, String::from("starts a unit with the new key"), Vec::new())?
                .starting(world.valued_starting(World::sides(true, true))?);
            let got = writer.apply(command).await;
            let what = format!("{} starts a unit with the key made after the rotation", agent.name);
            support::say!("{what}: {}", said(&got));
            // Alice's Start grant was made before the rotation, so the new key acts under it; the reader holds no grant, so
            // the new key changes nothing.
            let met = if granted { matches!(got, Ok(Outcome::Applied(_))) } else { is_not_granted(&got) };
            let wanted = if granted { "applied" } else { "not granted" };
            if !met {
                return Err(Failure::unequal("what came of a start with the new key", wanted, &got).within(&what));
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_an_act_creates_a_grant_after_founding_and_only_within_its_own_grants() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let alice = Agent::new(&world, "Alice")?;
        let bob = Agent::new(&world, "Bob")?;
        for agent in [&alice, &bob] {
            ok(writer.apply(world.starts(&agent.unit)?).await, "an agent started")?;
            ok(writer.apply(world.command("an agent's key", Vec::new())?.beginning_key(agent.key_naming(&world, agent.id())?.public())).await, "an agent's key begun")?;
        }

        // Alice holds no Start: her start is refused before any grant.
        let before = writer.apply(alice.command(&world, "starts a unit", Vec::new())?.starting(world.valued_starting(World::sides(true, true))?)).await;
        support::say!("Alice starts before any grant: {}", said(&before));
        if !is_not_granted(&before) {
            return Err(Failure::unrefused(&NodeRefusal::NotGranted, &before).within("Alice starts before any grant"));
        }

        // The first agent creates a Start grant held by Alice: an act after founding, allowed because it holds Grant and Start.
        ok(writer.apply(world.command("creates a Start grant for Alice", Vec::new())?.creating_grant(&NewGrant::new(Operation::Start, &alice.unit))?).await, "the first agent creates a grant after founding")?;
        ok(writer.apply(alice.command(&world, "starts a unit", Vec::new())?.starting(world.valued_starting(World::sides(true, true))?)).await, "Alice starts under the grant created after founding")?;

        // An agent with no Grant cannot create one.
        let bob_creates = writer.apply(bob.command(&world, "creates a Move grant", Vec::new())?.creating_grant(&NewGrant::new(Operation::Move, &bob.unit))?).await;
        support::say!("Bob, holding no Grant, creates a Move grant: {}", said(&bob_creates));
        denied(bob_creates, &Cause::of_node(NodeRefusal::NotGranted), "an agent with no Grant cannot create one")?;

        // The first agent gives Bob the Grant grant; Bob now holds Grant but not Move, so a Move grant is wider than he holds.
        ok(writer.apply(world.command("creates a Grant grant for Bob", Vec::new())?.creating_grant(&NewGrant::new(Operation::Grant, &bob.unit))?).await, "the first agent gives Bob Grant")?;
        let too_wide = writer.apply(bob.command(&world, "creates a Move grant beyond what it holds", Vec::new())?.creating_grant(&NewGrant::new(Operation::Move, &bob.unit))?).await;
        support::say!("Bob, holding Grant but not Move, creates a Move grant: {}", said(&too_wide));
        denied(too_wide, &Cause::of_node(NodeRefusal::GrantCreatedNotHeld), "a creator may not grant an operation it does not hold")?;
        Ok(())
    })
}

/// The grant node of `operation` the founding act began.
pub(crate) async fn grant_node(lane: &Lane, writer: &Writer, operation: Operation) -> Result<NodeHeader<base::mark::Read>, Failure> {
    let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, writer, GrantColumn::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| Failure::missing("grant node of the operation", &operation))?;
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| Failure::missing("node row of the grant node", &granted.node()))
}
