//! Adversarial (2026-11-14), the act and its action (design.md sections 3, 4.2, 4.5; Decided 2026-11-14b).

use crate::common::{Attack as _, Mounting as _, Lane, REGISTERING, World, applied, ok, one, refused, rows, run, two_walls};
use crate::tamper::{Attacker, Landed, place};
use support::failure::Failure;
use action::Row as ActionRow;
use action::fact::Row as ActionFactRow;
use action::node::{Row as ActNodeRow, Used};
use action::operation::Operation;
use base::fact::FactValue;
use base::id;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{ActFact, Command, Declare};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::grant::Row as GrantRow;
use engine::outcome::Outcome;
use engine::sealing::{BlockColumn, BlockRow, Sealed};
use engine::writer::Writer;
use node::fact::{Ask, Decision};
use node::refusal::Refusal as NodeRefusal;
use base::id as attribute;
use record::path::Move;
use seal::publish::Publication;
use store::action::Column as ActionColumn;
use store::action::fact::Column as ActionFactColumn;
use store::action::node::Column as ActNodeColumn;
use store::node::FactColumn as NodeFactColumn;
use store::stored::{Cell, Stored};
use transaction::refusal::Refusal as TransactionRefusal;

async fn approval(world: &World, writer: &Writer) -> Result<Ask, Failure> {
    let declaration = FactDeclaration::parse(&attribute::issue().to_string(), &StatedLimits::yes_no(0, 1))?;
    ok(writer.apply(world.declaring("declares a yes or no")?.declaring(Declare::Fact(declaration.clone()))).await, "a yes or no")?;
    Ok(Ask::from(declaration.approve(Decision::Approved)?))
}

async fn node_facts(lane: &Lane, writer: &Writer) -> Result<usize, Failure> {
    let held: Vec<node::FactRow<base::mark::Read>> = rows(&lane.walls, writer, NodeFactColumn::Table).await?;
    Ok(held.len())
}

async fn commit_of(lane: &Lane, writer: &Writer, transaction: Uuid) -> Result<i64, Failure> {
    let blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, writer, BlockColumn::Table).await?;
    blocks.iter().find(|block| block.sealed() == Sealed::Act(transaction)).map(BlockRow::sequence).ok_or_else(|| Failure::missing("block that seals this transaction", &transaction))
}

async fn names(lane: &Lane, writer: &Writer, commit: i64) -> Result<bool, Failure> {
    let report = lane.walls.verify(writer, &Publication::Nothing).await?;
    Ok(report.findings().iter().any(|finding| finding.at() == seal::verify::At::Commit(commit)))
}

#[test]
fn enforced_a_refused_act_states_no_fact_on_its_node_beside_an_applied_act_that_does() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let approved = approval(&world, &writer).await?;
        let before = node_facts(&lane, &writer).await?;
        ok(writer.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?.stating(approved.clone())).await, "a start stating an approval")?;
        let good = node_facts(&lane, &writer).await?;
        if Some(good) != before.checked_add(1) {
            return Err(Failure::unequal("the node facts after an applied act's approval, one more", &before.checked_add(1), &good));
        }
        let done = refused(
            writer.apply(world.delivered(world.command("calls no operation", Vec::new())?.stating(approved))?).await,
            &Cause::of_node(NodeRefusal::OperationNotOne),
            "an act that calls no operation",
        )?;
        let after = node_facts(&lane, &writer).await?;
        if after == good {
            Ok(())
        } else {
            Err(Failure::unequal("FAULT: the node facts after a refused act, no approval standing on it", &good, &after).within(&done.transaction()))
        }
    })
}

#[test]
fn immutable_an_act_nodes_grant_moved_to_another_grant_node_around_the_engine_is_named_at_its_commit() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let done = applied(writer.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await, "a start")?;
        let acts: Vec<ActNodeRow<Cause, base::mark::Read>> = rows(&lane.walls, &writer, ActNodeColumn::Table).await?;
        let act = acts.iter().find(|row| row.transaction() == done.transaction()).ok_or_else(|| Failure::missing("act node of this transaction", &done.transaction()))?;
        let used = match act.used() {
            Used::Grants(grants) => match grants.first() {
                Some(used) => *used,
                None => return Err(Failure::missing("grant an applied start used", act)),
            },
            Used::Nothing => return Err(Failure::missing("grant an applied start used", act)),
        };
        let grants: Vec<GrantRow<base::mark::Read>> = rows(&lane.walls, &writer, store::grant::Column::Table).await?;
        let other = grants.iter().find(|row| row.node() != used && row.operation() == Operation::Found).map(GrantRow::node).ok_or_else(|| Failure::missing("founding grant", &grants))?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.set::<ActNodeRow<Cause>>(&act.cells()?, place::<ActNodeRow<Cause>>(&ActNodeColumn::Grant)?, &Cell::Id(other)).await? != Landed::Accepted {
            return Err(Failure::unequal("a grant of the wall written around the engine", &Landed::Accepted, &"refused by the database"));
        }
        let commit = commit_of(&lane, &writer, done.transaction()).await?;
        if names(&lane, &writer, commit).await? { Ok(()) } else { Err(Failure::missing("FAULT: finding at the commit of an act node's grant moved to the founding grant", &commit)) }
    })
}

#[test]
fn immutable_two_actions_facts_swapped_around_the_engine_are_named_at_both_commits() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let limits = StatedLimits::number(1, 10);
        let (first_attr, second_attr) = (attribute::issue(), attribute::issue());
        ok(
            writer
                .apply(
                    world
                        .declaring("two numbers")?
                        .declaring(Declare::Fact(FactDeclaration::parse(&first_attr.to_string(), &limits)?))
                        .declaring(Declare::Fact(FactDeclaration::parse(&second_attr.to_string(), &limits)?)),
                )
                .await,
            "declared",
        )?;
        ok(writer.apply(world.moves_to("moves to the operation kind that starts a unit", REGISTERING, world.registering_kind(&[first_attr, second_attr])?, &[first_attr, second_attr]).await?).await, "the wall moves to the operation kind")?;
        let first = applied(writer.apply(world.registers("registers a unit, stating 4")?.action_stating(ActFact::new(first_attr, FactValue::number(4)))).await, "4")?;
        let second = applied(writer.apply(world.registers("registers a unit, stating 6")?.action_stating(ActFact::new(second_attr, FactValue::number(6)))).await, "6")?;
        let actions: Vec<ActionRow<base::mark::Read>> = rows(&lane.walls, &writer, ActionColumn::Table).await?;
        let action_of = |tx: Uuid| actions.iter().find(|row| row.transaction() == tx).map(ActionRow::id).ok_or_else(|| Failure::missing("action of this transaction", &tx));
        let (a, b) = (action_of(first.transaction())?, action_of(second.transaction())?);
        let facts: Vec<ActionFactRow<'static, base::mark::Read>> = rows(&lane.walls, &writer, ActionFactColumn::Table).await?;
        // The structure the swap is made on: each action is realized under the operation kind its act calls, and holds its one fact, of
        // its own attribute.
        for (holder, attribute) in [(a, first_attr), (b, second_attr)] {
            let row = actions.iter().find(|row| row.id() == holder).ok_or_else(|| Failure::missing("action of this id", &holder))?;
            if row.under().name() != REGISTERING || row.under().version() != 1 {
                return Err(Failure::unequal("what an action of a registration is realized under", &(REGISTERING, 1), &row.under()));
            }
            let held: Vec<String> = facts.iter().filter(|fact| fact.action() == holder).map(|fact| format!("{fact:?}")).collect();
            if held.len() != 1 || !held.iter().all(|fact| fact.contains(&attribute.to_string())) {
                return Err(Failure::unequal("the facts of an action of a registration, one of its attribute", &attribute, &held));
            }
        }
        let cells_of = |holder: Uuid| -> Result<Vec<Cell>, Failure> { Ok(facts.iter().find(|row| row.action() == holder).ok_or_else(|| Failure::missing("fact of this action", &holder))?.cells()?) };
        let (a_cells, b_cells) = (cells_of(a)?, cells_of(b)?);
        let at = place::<ActionFactRow<'static>>(&ActionFactColumn::Action)?;
        let attacker = Attacker::connect(&lane.url).await?;
        if attacker.set::<ActionFactRow<'static>>(&a_cells, at, &Cell::Id(b)).await? != Landed::Accepted
            || attacker.set::<ActionFactRow<'static>>(&b_cells, at, &Cell::Id(a)).await? != Landed::Accepted
        {
            return Err(Failure::unequal("the swap written around the engine", &Landed::Accepted, &"refused by the database"));
        }
        let (one_commit, two_commit) = (commit_of(&lane, &writer, first.transaction()).await?, commit_of(&lane, &writer, second.transaction()).await?);
        if names(&lane, &writer, one_commit).await? && names(&lane, &writer, two_commit).await? {
            Ok(())
        } else {
            Err(Failure::missing("FAULT: finding at each commit of two actions' facts swapped", &(one_commit, two_commit)))
        }
    })
}

#[test]
fn isolated_two_walls_acting_under_one_transaction_id_each_hold_only_their_own_act() -> Result<(), Failure> {
    run(async {
        let (world, other, lane, here, there) = two_walls().await?;
        let mine = world.starts(&world.valued_starting(World::sides(true, true))?)?;
        let done = applied(here.apply(mine.clone()).await, "the first wall's act")?;
        let theirs = Command::beside(&mine, other.received()?, String::from("the same id on another wall"), Vec::new())?.starting(other.valued_starting(World::sides(true, true))?);
        let _theirs = applied(there.apply(theirs).await, "the second wall is not refused for the first wall's id")?;
        for writer in [&here, &there] {
            let acts: Vec<ActNodeRow<Cause, base::mark::Read>> = rows(&lane.walls, writer, ActNodeColumn::Table).await?;
            let sharing: Vec<&ActNodeRow<Cause, base::mark::Read>> = acts.iter().filter(|row| row.transaction() == done.transaction()).collect();
            let [act] = sharing.as_slice() else { return Err(Failure::unequal("the act nodes of the id on this wall", &1, &sharing).within(&writer.wall())) };
            let members = lane.walls.act_members(writer, act.node()).await?;
            if members.len() != 4 {
                return Err(Failure::unequal("FAULT: the members of the act node on this wall", &4, &members).within(&writer.wall()));
            }
            let report = lane.walls.verify(writer, &Publication::Nothing).await?;
            if !report.findings().is_empty() {
                return Err(Failure::standing("FAULT: the findings of this wall", report.findings()).within(&writer.wall()));
            }
        }
        Ok(())
    })
}

#[test]
fn limit_a_refusal_repeated_after_a_refusal_of_another_cause_with_no_applied_act_between_takes_the_minimum_log() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&unit)?).await, "an applied act of the agent")?;
        let unknown = Cause::Transaction(TransactionRefusal::PathUnitUnknown);
        let first = refused(writer.apply(world.change(id::issue(), 1)?).await, &unknown, "X")?;
        match writer.apply(world.change(id::issue(), 1)?).await {
            Ok(Outcome::Repeated(done)) if done.first() == first.transaction() => {}
            other => return Err(Failure::unequal("X then X, Repeated of the first", &first.transaction(), &other)),
        }
        let line = Move::declared(id::issue(), World::amount(1)?, world.treasury()?, unit.unit())?;
        let _other = refused(writer.apply(world.command("a stray measure", vec![line])?).await, &Cause::Declaration(DeclarationRefusal::MeasureNotDeclared), "Y")?;
        match writer.apply(world.change(id::issue(), 1)?).await {
            Ok(Outcome::Repeated(done)) if done.cause() == unknown && done.first() == first.transaction() => Ok(()),
            other => Err(Failure::unequal("FAULT: X, Y, X with no applied act between, the last Repeated of the first", &first.transaction(), &other)),
        }
    })
}
