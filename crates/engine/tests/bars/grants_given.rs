//! An agent gives only what it holds, its grant's scope included (docs/design.md 4.5: "an agent may grant only what it holds"; ADR
//! 0009: "a grant cannot widen its creator's reach"; docs/defects.md row 148). The whole class is held here: the three ways an act
//! gives a grant (it creates one, it joins a member to a grant node, it begins a key for another agent), each of the four clauses a
//! grant is limited by, and a read grant beside the write grants. Each refusal has its good case beside it: a grant as wide as the
//! giver's own, or narrower, is given.

use crate::agent_grants::{Agent, grant_node};
use crate::common::{Lane, World, denied, ok, one, rows, run, shown};
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::NewGrant;
use engine::grant::{Clause, Clauses, Row as GrantRow};
use engine::writer::Writer;
use node::Header as NodeHeader;
use node::refusal::Refusal as NodeRefusal;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use store::grant::Column as GrantColumn;
use store::node::Column as NodeColumn;

/// What a giver holds Move within, and the scopes it may and may not give.
struct Case {
    /// The clause, in a word.
    clause: &'static str,
    /// The one scope the giver holds Move within.
    held: Clauses,
    /// Scopes no wider than the held one.
    narrower: Vec<Clauses>,
    /// Scopes wider than the held one, or not proven narrower.
    wider: Vec<Clauses>,
}

/// The scope of one clause.
fn only(clause: Clause) -> Clauses {
    Clauses::open().within(clause)
}

/// The rule "the fact `attribute` is less than `most`".
fn below(attribute: Uuid, most: i64) -> Result<Clause, String> {
    let left = Operand::Fact { holder: Holder::Unit, attribute, fact_type: FactType::Number };
    Guard::declared(left, Operator::LessThan, Operand::Constant(Value::fact(FactValue::number(most)))).map(Clause::Holds).map_err(shown)
}

/// The four clauses, each held alone by a giver of its own.
fn cases() -> Result<Vec<Case>, String> {
    let (first, second, stray) = (id::issue(), id::issue(), id::issue());
    let (measure, other) = (id::issue(), id::issue());
    let kind = |name: &str| Clause::Kind(String::from(name));
    let moves = |measure: Uuid, at_most: i64| Clause::Moves { measure, at_most };
    Ok(vec![
        Case {
            clause: "Kind",
            held: only(kind("Record")),
            narrower: vec![only(kind("Record")).within(moves(measure, 1))],
            wider: vec![Clauses::open(), only(kind("Other")), only(moves(measure, 1))],
        },
        Case {
            clause: "Fields",
            held: only(Clause::Fields([first, second].into())),
            narrower: vec![only(Clause::Fields([first].into())), only(kind("Record")).within(Clause::Fields([first, second].into()))],
            wider: vec![Clauses::open(), only(Clause::Fields([first, stray].into())), only(kind("Record"))],
        },
        Case {
            clause: "Holds",
            held: only(below(first, 100)?),
            narrower: vec![only(below(first, 100)?).within(kind("Record"))],
            // A rule that is not the held one is refused also where it is the stricter: no comparison of two rules proves it.
            wider: vec![Clauses::open(), only(below(first, 101)?), only(below(first, 50)?)],
        },
        Case {
            clause: "Moves",
            held: only(moves(measure, 10)),
            narrower: vec![only(moves(measure, 9)), only(moves(measure, 10)).within(kind("Record"))],
            wider: vec![Clauses::open(), only(moves(measure, 11)), only(moves(other, 1))],
        },
    ])
}

/// A grant of `operation` within `scope`, held by `holder`.
fn grant_of(operation: Operation, scope: &Clauses, holder: &Agent) -> NewGrant {
    scope.clauses().cloned().fold(NewGrant::new(operation, &holder.unit), NewGrant::within)
}

/// An agent started on the wall by the first agent, under a key of its own.
async fn started(world: &World, writer: &Writer, name: &'static str) -> Result<Agent, String> {
    let agent = Agent::new(world, name)?;
    ok(writer.apply(world.starts(&agent.unit)?).await, "an agent started")?;
    ok(writer.apply(world.command("an agent's key", Vec::new())?.beginning_key(agent.key_naming(world, agent.id())?.public())).await, "an agent's key begun")?;
    Ok(agent)
}

/// `holder` given `operation` within `scope` by the first agent, which holds every grant open.
async fn granted(world: &World, writer: &Writer, holder: &Agent, operation: Operation, scope: &Clauses) -> Result<(), String> {
    let gives = world.command("the first agent gives a grant", Vec::new())?.creating_grant(&grant_of(operation, scope, holder)).map_err(shown)?;
    ok(writer.apply(gives).await, "the first agent gives a grant")
}

/// An agent that holds Grant, Join and BeginKey open, and `operation` within `scope` alone.
async fn giver(world: &World, writer: &Writer, operation: Operation, scope: &Clauses) -> Result<Agent, String> {
    let agent = started(world, writer, "the giver").await?;
    for gives in [Operation::Grant, Operation::Join, Operation::BeginKey] {
        granted(world, writer, &agent, gives, &Clauses::open()).await?;
    }
    granted(world, writer, &agent, operation, scope).await?;
    Ok(agent)
}

/// The grant nodes of `operation` within `scope`, in the order the wall holds them.
async fn nodes_of(lane: &Lane, writer: &Writer, operation: Operation, scope: &Clauses) -> Result<Vec<NodeHeader<base::mark::Read>>, String> {
    let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, writer, GrantColumn::Table).await?;
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    Ok(nodes.into_iter().filter(|node| grants.iter().any(|row| row.node() == node.id() && row.operation() == operation && row.scope() == scope)).collect())
}

/// The one grant node of `operation` within `scope`.
async fn node_of(lane: &Lane, writer: &Writer, operation: Operation, scope: &Clauses) -> Result<NodeHeader<base::mark::Read>, String> {
    let mut found = nodes_of(lane, writer, operation, scope).await?;
    match (found.pop(), found.is_empty()) {
        (Some(node), true) => Ok(node),
        (Some(_) | None, true | false) => Err(String::from("want one grant node of the operation and scope")),
    }
}

#[test]
fn enforced_a_grant_created_is_no_wider_than_its_creators_in_any_clause() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let holder = started(&world, &writer, "the holder").await?;
        for case in cases()? {
            let giver = giver(&world, &writer, Operation::Move, &case.held).await?;
            for scope in &case.wider {
                let creates = giver.command(&world, "creates a wider grant", Vec::new())?.creating_grant(&grant_of(Operation::Move, scope, &holder)).map_err(shown)?;
                denied(writer.apply(creates).await, Cause::of_node(NodeRefusal::GrantCreatedNotHeld), &format!("{}: created wider, {scope:?}", case.clause))?;
            }
            for scope in std::iter::once(&case.held).chain(&case.narrower) {
                let creates = giver.command(&world, "creates a grant it holds", Vec::new())?.creating_grant(&grant_of(Operation::Move, scope, &holder)).map_err(shown)?;
                ok(writer.apply(creates).await, &format!("{}: created no wider, {scope:?}", case.clause))?;
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_a_member_is_joined_to_no_grant_node_wider_than_the_joiners_own_grant_in_any_clause() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let holder = started(&world, &writer, "the holder").await?;
        let open = grant_node(&lane, &writer, Operation::Move).await?;
        for case in cases()? {
            let giver = giver(&world, &writer, Operation::Move, &case.held).await?;
            let joins = |node: &NodeHeader<base::mark::Read>| -> Result<_, String> { Ok(giver.command(&world, "joins a member to a grant node", Vec::new())?.joining(&holder.unit, node)) };
            let given_wider = Cause::of_node(NodeRefusal::GrantGivenNotHeld);
            // The open grant of the founding act, then each wider scope on a node of its own, held by an agent of its own.
            denied(writer.apply(joins(&open)?).await, given_wider.clone(), &format!("{}: joined to the open grant", case.clause))?;
            for scope in case.wider.iter().filter(|scope| **scope != Clauses::open()) {
                let wide = started(&world, &writer, "the wide holder").await?;
                granted(&world, &writer, &wide, Operation::Move, scope).await?;
                let node = nodes_of(&lane, &writer, Operation::Move, scope).await?.pop().ok_or_else(|| String::from("no node of the wider grant"))?;
                denied(writer.apply(joins(&node)?).await, given_wider.clone(), &format!("{}: joined wider, {scope:?}", case.clause))?;
            }
            // The node of the giver's own grant is as wide as it holds, so the gate lets the join pass; the giver is a current member
            // of it and gives only the grant it holds, so the join applies (ADR 0009, row 128 token key sign-in).
            let own = nodes_of(&lane, &writer, Operation::Move, &case.held).await?.pop().ok_or_else(|| String::from("no node of the giver's own grant"))?;
            ok(writer.apply(joins(&own)?).await, &format!("{}: joined to the giver's own grant", case.clause))?;
            // A narrower grant the giver created is its own node, and it joins a second member to it.
            for scope in &case.narrower {
                let first = started(&world, &writer, "the first holder").await?;
                let creates = giver.command(&world, "creates a narrower grant", Vec::new())?.creating_grant(&grant_of(Operation::Move, scope, &first)).map_err(shown)?;
                ok(writer.apply(creates).await, &format!("{}: created narrower, {scope:?}", case.clause))?;
                let node = node_of(&lane, &writer, Operation::Move, scope).await?;
                ok(writer.apply(joins(&node)?).await, &format!("{}: joined narrower, {scope:?}", case.clause))?;
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_a_key_is_begun_for_no_agent_whose_grant_is_wider_than_the_beginners_in_any_clause() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        for case in cases()? {
            let giver = giver(&world, &writer, Operation::Move, &case.held).await?;
            for scope in &case.wider {
                let named = started(&world, &writer, "the named agent").await?;
                granted(&world, &writer, &named, Operation::Move, scope).await?;
                let key = Agent::new(&world, "a second key")?.key_naming(&world, named.id())?;
                let begins = giver.command(&world, "begins a key for a wider agent", Vec::new())?.beginning_key(key.public());
                denied(writer.apply(begins).await, Cause::of_node(NodeRefusal::GrantGivenNotHeld), &format!("{}: a key for a wider agent, {scope:?}", case.clause))?;
            }
            for scope in std::iter::once(&case.held).chain(&case.narrower) {
                let named = started(&world, &writer, "the named agent").await?;
                granted(&world, &writer, &named, Operation::Move, scope).await?;
                let key = Agent::new(&world, "a second key")?.key_naming(&world, named.id())?;
                let begins = giver.command(&world, "begins a key for an agent within its grants", Vec::new())?.beginning_key(key.public());
                ok(writer.apply(begins).await, &format!("{}: a key for an agent no wider, {scope:?}", case.clause))?;
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_a_scope_is_held_to_one_grant_of_the_giver_never_to_several_together() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let holder = started(&world, &writer, "the holder").await?;
        let (first, second) = (id::issue(), id::issue());
        let giver = giver(&world, &writer, Operation::Move, &only(Clause::Fields([first].into()))).await?;
        granted(&world, &writer, &giver, Operation::Move, &only(Clause::Fields([second].into()))).await?;
        let both = only(Clause::Fields([first, second].into()));
        let creates = giver.command(&world, "creates the two together", Vec::new())?.creating_grant(&grant_of(Operation::Move, &both, &holder)).map_err(shown)?;
        denied(writer.apply(creates).await, Cause::of_node(NodeRefusal::GrantCreatedNotHeld), "a scope two held grants cover only together")?;
        for field in [first, second] {
            let creates = giver.command(&world, "creates one of the two", Vec::new())?.creating_grant(&grant_of(Operation::Move, &only(Clause::Fields([field].into())), &holder)).map_err(shown)?;
            ok(writer.apply(creates).await, "a scope one held grant covers")?;
        }
        Ok(())
    })
}

#[test]
fn private_a_read_grant_given_by_a_join_or_a_key_opens_no_more_than_the_giver_reads() -> Result<(), String> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let named_read = only(Clause::Fields([world.attribute].into()));
        let giver = giver(&world, &writer, Operation::Read, &named_read).await?;
        let holder = started(&world, &writer, "the holder").await?;
        let given_wider = Cause::of_node(NodeRefusal::GrantGivenNotHeld);

        // The founding act's read of the whole wall: wider than the one attribute the giver reads, by a join and by a key.
        let whole = grant_node(&lane, &writer, Operation::Read).await?;
        denied(writer.apply(giver.command(&world, "joins a member to the whole read", Vec::new())?.joining(&holder.unit, &whole)).await, given_wider.clone(), "a join to the read of the whole wall")?;
        let reader = started(&world, &writer, "the whole reader").await?;
        granted(&world, &writer, &reader, Operation::Read, &Clauses::open()).await?;
        let key = Agent::new(&world, "a second key")?.key_naming(&world, reader.id())?;
        denied(writer.apply(giver.command(&world, "begins a key for the whole reader", Vec::new())?.beginning_key(key.public())).await, given_wider, "a key for an agent that reads the whole wall")?;

        // The attribute the giver reads, on a node it began: given by a join, and by a key for the agent that holds it.
        let first = started(&world, &writer, "the first reader").await?;
        let before = nodes_of(&lane, &writer, Operation::Read, &named_read).await?;
        let creates = giver.command(&world, "gives the read it holds", Vec::new())?.creating_grant(&grant_of(Operation::Read, &named_read, &first)).map_err(shown)?;
        ok(writer.apply(creates).await, "the giver creates the read it holds")?;
        let after = nodes_of(&lane, &writer, Operation::Read, &named_read).await?;
        let own = after.into_iter().find(|node| !before.iter().any(|held| held.id() == node.id())).ok_or_else(|| String::from("no node of the read the giver created"))?;
        ok(writer.apply(giver.command(&world, "joins a member to its read", Vec::new())?.joining(&holder.unit, &own)).await, "a join to the read the giver holds")?;
        let key = Agent::new(&world, "a second key")?.key_naming(&world, first.id())?;
        ok(writer.apply(giver.command(&world, "begins a key for its reader", Vec::new())?.beginning_key(key.public())).await, "a key for an agent that reads what the giver reads")
    })
}
