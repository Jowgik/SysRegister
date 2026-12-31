//! The membership row (docs/design.md, section 3): node, member, join or leave, a sequence per (node, member), the node's count
//! after it; current members and count are keyed reads. The member's atom is the store's shape, join or leave a typed flag.

use crate::common::{ActWorld, World, found, grant_node, lane, ok, denied, rows, run};
use support::failure::Failure;
use node::change::{Change, Step};
use store::node::change::Column as MembershipColumn;
use node::member::Member;
use node::roster::{Counted, Stood};
use node::refusal::Refusal as NodeRefusal;
use action::operation::Operation;
use store::stored::Stored;
use engine::cause::Cause;
use sea_query::PostgresQueryBuilder;

const ALL: [Operation; 4] = [Operation::Declare, Operation::Start, Operation::Join, Operation::Leave];

#[test]
fn ssot_the_store_holds_the_member_by_its_column_and_the_step_as_a_flag_and_no_text() -> Result<(), Failure> {
    let sql = <Change>::table().build(PostgresQueryBuilder);
    if sql.contains("text") || sql.contains("member_tag") || sql.contains("step") {
        return Err(Failure::unequal("the text columns of the memberships table", &"none", &sql));
    }
    for column in ["record_ref", "trigger_ref", "action_ref", "transaction_ref", "node_ref", "joined", "sequence", "place", "count_after"] {
        if !sql.contains(column) {
            return Err(Failure::missing("column of this name in the memberships table", &sql).within(column));
        }
    }
    Ok(())
}

#[test]
fn correct_join_leave_and_rejoin_are_numbered_per_member_and_per_node_and_read_by_key() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let member = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&member)?).await, "start the member")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::Leave).await?;
        let at = (node.id(), Member::Record(member.unit()));
        // The founding act joined the first agent: the node holds one member.
        ok(wall.writer.apply(wall.world.command("join", Vec::new())?.joining(&member, &node)).await, "join")?;
        let after_join = lane.walls.roster(&wall.writer, &[node.id()], std::slice::from_ref(&at)).await?;
        ok(wall.writer.apply(wall.world.command("leave", Vec::new())?.leaving(&member, &node)).await, "leave")?;
        let after_leave = lane.walls.roster(&wall.writer, &[node.id()], std::slice::from_ref(&at)).await?;
        ok(wall.writer.apply(wall.world.command("rejoin", Vec::new())?.joining(&member, &node)).await, "rejoin")?;
        let after_rejoin = lane.walls.roster(&wall.writer, &[node.id()], std::slice::from_ref(&at)).await?;
        let seen = |roster: &node::roster::Roster| {
            let count = match roster.tally(at.0) {
                Counted::Last(tally) => Some(tally.count()),
                Counted::Never => None,
            };
            match roster.standing(at.0, at.1.clone()) {
                Stood::Last(held) => Some((held.sequence(), matches!(held.step(), Step::Join), count)),
                Stood::Never => None,
            }
        };
        if seen(&after_join) != Some((1, true, Some(2))) || seen(&after_leave) != Some((2, false, Some(1))) || seen(&after_rejoin) != Some((3, true, Some(2))) {
            return Err(Failure::unequal("the sequence, the flag and the count after a join, a leave and a rejoin", &((1, true, 2), (2, false, 1), (3, true, 2)), &(seen(&after_join), seen(&after_leave), seen(&after_rejoin))));
        }
        let history: Vec<Change<base::mark::Read>> = rows(&lane.walls, &wall.writer, MembershipColumn::Table).await?;
        let mut own: Vec<&Change<base::mark::Read>> = history.iter().filter(|row| row.node() == node.id() && row.member() == at.1).collect();
        own.sort_by_key(|row| row.sequence());
        let steps: Vec<(i64, Step, i64)> = own.iter().map(|row| (row.sequence(), row.step(), row.count_after())).collect();
        if steps != vec![(1, Step::Join, 2), (2, Step::Leave, 1), (3, Step::Join, 2)] {
            return Err(Failure::unequal("the stored rows of the member", &[(1, Step::Join, 2), (2, Step::Leave, 1), (3, Step::Join, 2)], &steps));
        }
        let places: Vec<i64> = {
            let mut all: Vec<i64> = history.iter().filter(|row| row.node() == node.id()).map(Change::place).collect();
            all.sort_unstable();
            all
        };
        if places != vec![1, 2, 3, 4] {
            return Err(Failure::unequal("the node's places", &[1, 2, 3, 4], &places));
        }
        Ok(())
    })
}

#[test]
fn correct_a_join_of_a_member_and_a_leave_of_a_non_member_are_refused_beside_their_good_cases() -> Result<(), Failure> {
    run(async {
        let world = World::new();
        let lane = lane().await?;
        let wall = found(&lane, world, &ALL).await?;
        ok(wall.writer.apply(wall.world.bootstrap()?).await, "declare")?;
        let member = wall.world.starting()?;
        ok(wall.writer.apply(wall.world.starts(&member)?).await, "start the member")?;
        let node = grant_node(&lane.walls, &wall.writer, Operation::Leave).await?;
        denied(
            wall.writer.apply(wall.world.command("leave a non-member", Vec::new())?.leaving(&member, &node)).await,
            &Cause::of_node(NodeRefusal::NotMember),
            "a leave of a member who never joined",
        )?;
        ok(wall.writer.apply(wall.world.command("join", Vec::new())?.joining(&member, &node)).await, "join")?;
        denied(
            wall.writer.apply(wall.world.command("join again", Vec::new())?.joining(&member, &node)).await,
            &Cause::of_node(NodeRefusal::AlreadyMember),
            "a join of a current member",
        )?;
        ok(wall.writer.apply(wall.world.command("leave", Vec::new())?.leaving(&member, &node)).await, "leave")
    })
}
