//! Enforcement, correctness, concurrency and atomicity of a node's count rules (design.md section 3: "count rules per state ... checked
//! on every join, leave and state move"). A developer with a valid key moves a member's state or a node's state so that a count rule
//! breaks without any join or leave, races members into a node that has room for one, and begins a node in one act with members
//! past its size. Each attack stands beside its good case, so a refusal cannot be a refusal of everything.

use crate::rig::{Attrs, Rig, applied_count, raced, refusal_code, refusal_codes, run};
use engine::command::Changing;
use engine::command::Starting;
use support::failure::Failure;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::records::Sensitivity;

/// A node kind of two node states and the three states of a stock: an open node holds at most one open member, and a closed node
/// at most one draft member; every other pair of states has no bound.
fn pairing(attrs: &Attrs) -> Result<Membership, Failure> {
    let mut stating = Membership::stating(attrs.state, Sensitivity::NotSensitive, Access::Open, &["open", "closed"], &["draft", "open", "closed"], Direction::Flat)?;
    for node in ["open", "closed"] {
        for member in ["draft", "open", "closed"] {
            let one = (node, member) == ("open", "open") || (node, member) == ("closed", "draft");
            stating = stating.rule(node, member, if one { Count::at_most(1) } else { Count::any() }, Count::any())?;
        }
    }
    Ok(stating.declared()?)
}

#[test]
fn enforced_a_members_state_move_that_breaks_its_nodes_count_rule_is_refused_as_a_join_that_breaks_it_is() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let kind = Rig::first_of(rig.declares("pairing", vec![pairing(&attrs)?]).await?)?;
        wall.does(wall.moves_to(&kind)?, "the wall moves to the pairing kind").await?;
        let (one, two, three, four) = (rig.stock("one", 1)?, rig.stock("two", 2)?, rig.stock("three", 3)?, rig.stock("four", 4)?);
        wall.does(wall.command("starts four stocks")?.starting(one.clone()).starting(two.clone()).starting(three.clone()).starting(four.clone()), "four stocks").await?;
        wall.does(rig.steps(wall, one.unit(), "open")?, "the first stock opens").await?;
        let (begin, node) = rig.begins(wall, &kind, &[&one, &two], "open")?;
        wall.does(begin, "an open node, one member open and one in draft").await?;
        wall.does(wall.command("a stock in draft joins")?.joining(&three, &node), "a draft member joins: the open node bounds only its open members").await?;
        let by_move = wall.writer.apply(rig.steps(wall, two.unit(), "open")?).await;
        let move_code = refusal_code(&by_move, "WON: a member moved to open in a node that holds at most one open member, and the move was not refused")?;
        let now = rig.state_of(wall, two.unit()).await?;
        if now != "draft" {
            return Err(Failure::unequal("the state the refused move leaves the member in", "draft", &now));
        }
        wall.does(rig.steps(wall, four.unit(), "open")?, "a stock outside the node opens").await?;
        let by_join = wall.writer.apply(wall.command("a second open member joins")?.joining(&four, &node)).await;
        let join_code = refusal_code(&by_join, "the same breach by a join")?;
        support::say!("member state move into a full count: move {move_code}, join {join_code}");
        if (move_code, join_code) != ("JG1216", "JG1216") {
            return Err(Failure::unequal("one rule, one code: the refusal's code of the move and of the join", &("JG1216", "JG1216"), &(move_code, join_code)));
        }
        rig.audit(wall).await
    })
}

#[test]
fn enforced_a_nodes_state_move_that_breaks_a_count_rule_of_its_new_state_is_refused() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, attrs) = (&rig.a, rig.attrs.clone());
        let kind = Rig::first_of(rig.declares("pairing", vec![pairing(&attrs)?]).await?)?;
        wall.does(wall.moves_to(&kind)?, "the wall moves to the pairing kind").await?;
        let (one, two, three) = (rig.stock("one", 1)?, rig.stock("two", 2)?, rig.stock("three", 3)?);
        wall.does(wall.command("starts three stocks")?.starting(one.clone()).starting(two.clone()).starting(three.clone()), "three stocks").await?;
        let (begin, crowded) = rig.begins(wall, &kind, &[&one, &two], "open")?;
        wall.does(begin, "an open node of two draft members").await?;
        let (begin_alone, alone) = rig.begins(wall, &kind, &[&three], "open")?;
        wall.does(begin_alone, "an open node of one draft member").await?;
        let closes = |node: &node::link::Beginning| -> Result<engine::command::Command, Failure> {
            Ok(wall.command("closes the node")?.changing(Changing::node(node.id()).stating(attrs.stated("closed")?)))
        };
        wall.does(closes(&alone)?, "the node of one draft member closes: a closed node bounds its draft members at one").await?;
        let attack = wall.writer.apply(closes(&crowded)?).await;
        let code = refusal_code(&attack, "WON: a node of two draft members moved to closed, which holds at most one draft member, and the move was not refused")?;
        support::say!("node state move into a full count: {code}");
        if code != "JG1216" {
            return Err(Failure::unequal("the refusal's code of a node moved into a full count", "JG1216", code));
        }
        rig.audit(wall).await
    })
}

#[test]
fn concurrent_eight_members_racing_into_a_node_with_room_for_one_leave_exactly_one_in() -> Result<(), Failure> {
    run(8, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let first = rig.stock("first", 0)?;
        let others: Vec<Starting> = (0..8).map(|at| rig.stock("racer", at)).collect::<Result<_, _>>()?;
        let mut start = wall.command("starts the first stock and eight racers")?.starting(first.clone());
        for other in &others {
            start = start.starting(other.clone());
        }
        wall.does(start, "nine stocks").await?;
        let (begin, node) = rig.begins(wall, &rig.kinds.team, &[&first], "open")?;
        wall.does(begin, "an open team of one draft member: it holds at most two").await?;
        let mut joins = Vec::new();
        for other in &others {
            joins.push(wall.command("joins")?.joining(other, &node));
        }
        let answers = raced(wall, joins).await?;
        let made = applied_count(&answers);
        let refusals = refusal_codes(&answers);
        let members = rig.members_of(wall, node.id()).await?;
        support::say!("eight joins into a node of one with room for one more: {made} applied, refusals {refusals:?}, {members} members");
        if made != 1 || members != 2 || refusals.len() != 7 {
            return Err(Failure::unequal("the joins applied, the joins refused and the members of a node of at most two", &(1, 7, 2), &(made, refusals.len(), members)).within("WON"));
        }
        if refusals.iter().any(|code| *code != "JG1216") {
            return Err(Failure::unequal("the codes of the seven refusals of one rule", "JG1216 each", &refusals));
        }
        rig.audit(wall).await
    })
}

#[test]
fn atomic_an_act_that_begins_a_node_of_three_draft_members_past_its_size_leaves_no_node_and_no_membership() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (one, two, three) = (rig.stock("one", 1)?, rig.stock("two", 2)?, rig.stock("three", 3)?);
        wall.does(wall.command("starts three stocks")?.starting(one.clone()).starting(two.clone()).starting(three.clone()), "three stocks").await?;
        let changes_before: Vec<node::change::Change<base::mark::Read>> = crate::rig::rows(&rig.walls, &wall.writer).await?;
        let nodes_before: Vec<node::Header<base::mark::Read>> = crate::rig::rows(&rig.walls, &wall.writer).await?;
        let transactions = rig.transactions(wall).await?;
        let (begin, node) = rig.begins(wall, &rig.kinds.team, &[&one, &two, &three], "open")?;
        let attack = wall.writer.apply(begin).await;
        let code = refusal_code(&attack, "the act that begins a team of three draft members, which holds at most two")?;
        support::say!("a node begun past its size: {code}");
        let changes_after: Vec<node::change::Change<base::mark::Read>> = crate::rig::rows(&rig.walls, &wall.writer).await?;
        let nodes_after: Vec<node::Header<base::mark::Read>> = crate::rig::rows(&rig.walls, &wall.writer).await?;
        let after = rig.transactions(wall).await?;
        // The refusal is a transaction with an act node of its own (founder-rulings.md#transaction, "a refusal is a transaction"): one
        // transaction and one node more, and no membership row.
        let one_more = |was: usize| was.checked_add(1).ok_or_else(|| Failure::overflow("a count one higher"));
        if changes_after.len() != changes_before.len() || nodes_after.len() != one_more(nodes_before.len())? || after != one_more(transactions)? {
            return Err(Failure::unequal(
                "the membership rows, the nodes and the transactions after a refused act, one node and one transaction more for the refusal",
                &(changes_before.len(), one_more(nodes_before.len())?, one_more(transactions)?),
                &(changes_after.len(), nodes_after.len(), after),
            )
            .within(&("WON", code)));
        }
        let members = rig.members_of(wall, node.id()).await?;
        if members != 0 {
            return Err(Failure::unequal("the members of the node a refused act began", &0, &members).within("WON"));
        }
        let (second, third) = (rig.stock("second", 2)?, rig.stock("third", 3)?);
        wall.does(wall.command("starts two stocks")?.starting(second.clone()).starting(third.clone()), "two stocks").await?;
        let (begin_two, node_two) = rig.begins(wall, &rig.kinds.team, &[&second, &third], "open")?;
        wall.does(begin_two, "the same act with two members, the size the node holds").await?;
        let held = rig.members_of(wall, node_two.id()).await?;
        if held != 2 {
            return Err(Failure::unequal("the members of the good case", &2, &held));
        }
        rig.audit(wall).await
    })
}
