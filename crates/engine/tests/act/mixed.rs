//! A mixed act (docs/design.md 4.2 and 4.5): one atomic act carries a set of unit primitives across units, applied whole or
//! refused whole by the one wall writer, and its grant gate needs the grant of every operation it calls.

use crate::common::{World, act_node, applied, count, denied, not_granted, ok, rows, run};
use fixture::mounted::{Mounting as _, one};
use support::failure::Failure;
use action::node::Used;
use action::operation::{Called, Operation};
use base::fact::FactValue;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, FactAsk, Starting};
use engine::writer::Writer;
use node::change::{Change, Step};
use node::link::Beginning;
use node::member::Member;
use record::fact::{FactRow, Stance};
use record::refusal::Refusal as RecordRefusal;
use record::value::HoldingRow;
use std::collections::BTreeSet;
use store::node::change::Column as MembershipColumn;
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::transaction::path::Column as PathColumn;

/// A node begun by `first` and `others`, applied; the node the caller holds.
async fn node_begun(world: &World, writer: &Writer, first: &Starting, others: &[&Starting]) -> Result<Beginning, Failure> {
    let command = world.command("begins a node", Vec::new())?;
    let mut node = Beginning::by(world.wall, command.transaction(), 0, first, fixture::shared::node_under()?)?
        .stating(fixture::shared::node_open()?);
    for other in others {
        node = node.with(*other);
    }
    ok(writer.apply(command.beginning(node.clone())).await, "a node begun")?;
    Ok(node)
}

/// What each table the record keeps of state held before an act: units, versions, facts, holdings, paths and memberships.
/// The act's own node row is not a part of its content and stands for the refusal itself.
async fn sizes(lane: &crate::common::Lane, writer: &Writer) -> Result<[i64; 6], Failure> {
    Ok([
        count(&lane.walls, writer, StartColumn::Table).await?,
        count(&lane.walls, writer, VersionColumn::Table).await?,
        count(&lane.walls, writer, FactColumn::Table).await?,
        count(&lane.walls, writer, HoldingColumn::Table).await?,
        count(&lane.walls, writer, PathColumn::Table).await?,
        count(&lane.walls, writer, MembershipColumn::Table).await?,
    ])
}

#[test]
fn atomic_a_mixed_act_of_start_state_retract_join_leave_and_move_applies_whole_and_records_every_operation() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let host = world.valued_starting(World::sides(true, true))?;
        let other = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&host)?).await, "the host starts")?;
        ok(writer.apply(world.starts(&other)?).await, "the other unit starts")?;
        let leave = node_begun(&world, &writer, &host, &[&other]).await?;
        let join = node_begun(&world, &writer, &other, &[]).await?;
        let fresh = world.valued_starting(World::sides(false, true))?;
        let retracted = FactValue::text(base::text::parse("a name")?)?;
        let retract = FactAsk::new(world.attribute, retracted, Stance::Retract);
        let command = world.command("a mixed act", vec![world.path(3, host.unit(), other.unit())?])?.starting(fresh.clone())
            .changing(Changing::new(other.unit()).stating(world.fact("other renamed")?))
            .changing(Changing::new(host.unit()).stating(retract))
            .joining(&host, &join)
            .leaving(&host, &leave);
        let done = applied(writer.apply(command).await, "the mixed act")?;
        let node = act_node(&lane.walls, &writer, done.transaction()).await?;
        let wanted = Called::Many(BTreeSet::from([Operation::Start, Operation::State, Operation::Retract, Operation::Join, Operation::Leave, Operation::Move]));
        if node.called() != wanted {
            return Err(Failure::unequal("the operations the mixed act's node records", &wanted, &node.called()));
        }
        match node.used() {
            Used::Grants(grants) => {
                if grants.len() != 6 {
                    return Err(Failure::unequal("the grants the mixed act used, one for each of its operations", &6, &grants));
                }
            }
            Used::Nothing => return Err(Failure::unequal("the grants an applied mixed act used", &6, &Used::Nothing)),
        }
        let starts: Vec<record::start::Start<Read>> = rows(&lane.walls, &writer, StartColumn::Table).await?;
        if !starts.iter().any(|row| row.unit() == fresh.unit() && row.tx() == done.transaction()) {
            return Err(Failure::missing("start of the mixed act's unit", &starts).within(&fresh.unit()));
        }
        let facts: Vec<FactRow<Read>> = rows(&lane.walls, &writer, FactColumn::Table).await?;
        if !facts.iter().any(|row| row.tx() == done.transaction() && row.unit() == other.unit() && row.stance() == Stance::Assert)
            || !facts.iter().any(|row| row.tx() == done.transaction() && row.unit() == host.unit() && row.stance() == Stance::Retract)
        {
            return Err(Failure::missing("fact of one unit stated and of another retracted in the mixed act's transaction", &facts));
        }
        let holdings: Vec<HoldingRow<Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        if !holdings.iter().any(|row| row.tx() == done.transaction() && row.unit() == host.unit() && row.amount() == -3)
            || !holdings.iter().any(|row| row.tx() == done.transaction() && row.unit() == other.unit() && row.amount() == 3)
        {
            return Err(Failure::missing("value moved from the host to the other unit", &holdings));
        }
        let memberships: Vec<Change<Read>> = rows(&lane.walls, &writer, MembershipColumn::Table).await?;
        let joined = memberships.iter().any(|row| row.transaction() == done.transaction() && row.node() == join.id() && row.member() == Member::Record(host.unit()) && row.step() == Step::Join);
        let left = memberships.iter().any(|row| row.transaction() == done.transaction() && row.node() == leave.id() && row.member() == Member::Record(host.unit()) && row.step() == Step::Leave);
        if !joined || !left {
            return Err(Failure::unequal("the mixed act's memberships, one joined and one left", &(true, true), &(joined, left)));
        }
        Ok(())
    })
}

#[test]
fn atomic_a_refused_mixed_act_leaves_no_row_of_its_parts() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let host = world.valued_starting(World::sides(true, true))?;
        let locked = world.valued_starting(World::sides(false, true))?;
        ok(writer.apply(world.starts(&host)?).await, "the host starts")?;
        ok(writer.apply(world.starts(&locked)?).await, "the locked unit starts")?;
        let node = node_begun(&world, &writer, &host, &[]).await?;
        let fresh = world.valued_starting(World::sides(false, true))?;
        let before = sizes(&lane, &writer).await?;
        let command = world.command("a mixed act that overdraws", vec![world.path(1, locked.unit(), host.unit())?])?.starting(fresh)
            .changing(Changing::new(host.unit()).stating(world.fact("renamed")?))
            .joining(&host, &node);
        denied(writer.apply(command).await, &Cause::Record(RecordRefusal::HoldingBelowZero), "a mixed act with one refused part")?;
        let after = sizes(&lane, &writer).await?;
        if before == after {
            Ok(())
        } else {
            Err(Failure::unequal("the rows of each table after a refused mixed act", &before, &after))
        }
    })
}

#[test]
fn enforced_a_mixed_act_missing_the_grant_for_any_operation_it_calls_is_refused_whole_with_jg1032() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        world.withheld = vec![Operation::State, Operation::Move];
        let (lane, writer) = one(&mut world).await?;
        let host = world.valued_starting(World::sides(true, true))?;
        ok(writer.apply(world.starts(&host)?).await, "the host starts")?;
        let treasury = world.treasury()?;
        let before = sizes(&lane, &writer).await?;
        // Start and State: the State grant is missing.
        let state_missing = world.command("starts and states", Vec::new())?.starting(world.valued_starting(World::sides(false, true))?).changing(Changing::new(host.unit()).stating(world.fact("renamed")?));
        denied(writer.apply(state_missing).await, &not_granted(), "a mixed act missing the grant of State")?;
        // Start and Move: the Move grant is missing.
        let move_missing = world.command("starts and moves", vec![world.path(1, treasury, host.unit())?])?.starting(world.valued_starting(World::sides(false, true))?);
        denied(writer.apply(move_missing).await, &not_granted(), "a mixed act missing the grant of Move")?;
        let after = sizes(&lane, &writer).await?;
        if before != after {
            return Err(Failure::unequal("the rows of each table after a refused mixed act", &before, &after));
        }
        // The one operation the agent holds still acts.
        ok(writer.apply(world.starts(&world.valued_starting(World::sides(false, true))?)?).await, "the Start grant still acts")
    })
}
