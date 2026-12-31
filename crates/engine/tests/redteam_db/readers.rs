//! Isolation through the readers that are not `Walls::select` (promise 8; design.md section 12: "Isolated: wall on every key"; core-rules.md
//! bar 6: "another company reads and writes none of it"). The first red team asked `select` for another wall's rows. The engine has
//! four more readers a caller of wall B holds, each with a wall of its own to name: `current_facts`, `act_members`, `roster` and
//! `count`; and a command may name the version of a unit it read (`Reading`), which carries a wall of its own. A developer of wall B
//! hands each of them what only wall A holds. Each stands beside its good case: wall A reads its own.

use crate::rig::{Rig, refusal_code, run};
use record::start::Start;
use record::state::VersionRow;
use support::failure::Failure;

#[test]
fn isolated_the_facts_of_a_unit_of_wall_a_are_read_by_no_writer_of_wall_b() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("only in a", 7)?;
        rig.a.does(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let own = rig.walls.current_facts(&rig.a.writer, stock.unit()).await?;
        if own.is_empty() {
            return Err(Failure::missing("fact wall A reads of its own unit, without which the check below passes for nothing", &stock.unit()));
        }
        let theirs = rig.walls.current_facts(&rig.b.writer, stock.unit()).await?;
        if theirs.is_empty() { Ok(()) } else { Err(Failure::standing("fact of a unit of wall A read by a writer of wall B", &theirs).within("WON")) }
    })
}

#[test]
fn isolated_the_members_of_an_act_node_of_wall_a_are_read_by_no_writer_of_wall_b() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("only in a", 7)?;
        let act = rig.a.applies(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let act_node = fixture::lane::act_node(&rig.walls, &rig.a.writer, act.transaction()).await?.node();
        let own = rig.walls.act_members(&rig.a.writer, act_node).await?;
        if own.is_empty() {
            return Err(Failure::missing("member wall A reads of its own act node, without which the check below passes for nothing", &act_node));
        }
        match rig.walls.act_members(&rig.b.writer, act_node).await {
            Err(refusal) => {
                support::say!("act members of another wall's act node: {refusal:?}");
                Ok(())
            }
            Ok(members) if members.is_empty() => Ok(()),
            Ok(members) => Err(Failure::unequal("the members of an act node of wall A read by a writer of wall B", "none", &members).within("WON")),
        }
    })
}

#[test]
fn isolated_the_roster_of_a_node_of_wall_a_is_read_empty_by_a_writer_of_wall_b() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let (one, two) = (rig.stock("one", 1)?, rig.stock("two", 2)?);
        rig.a.does(rig.a.command("starts two stocks")?.starting(one.clone()).starting(two.clone()), "two stocks of wall A").await?;
        let (begin, node) = rig.begins(&rig.a, &rig.kinds.team, &[&one, &two], "open")?;
        rig.a.does(begin, "a team of two in wall A").await?;
        let own = rig.members_of(&rig.a, node.id()).await?;
        if own != 2 {
            return Err(Failure::unequal("the members wall A reads of its own team, without which the check below passes for nothing", &2, &own));
        }
        let changes: Vec<node::change::Change<base::mark::Read>> = crate::rig::rows(&rig.walls, &rig.a.writer).await?;
        let pairs: Vec<(base::id::Uuid, node::member::Member)> = changes.iter().map(|change| (change.node(), change.member())).collect();
        let mine = rig.walls.roster(&rig.a.writer, &[node.id()], &pairs).await?;
        let yours = rig.walls.roster(&rig.b.writer, &[node.id()], &pairs).await?;
        let counted = |roster: &node::roster::Roster| match roster.members(node.id()) {
            node::roster::Joined::Ever(members) => members.len(),
            node::roster::Joined::Never => 0,
        };
        if counted(&mine) != 2 {
            return Err(Failure::unequal("the members the roster of wall A holds of its own team, without which the check below passes for nothing", &2, &counted(&mine)));
        }
        if counted(&yours) == 0 { Ok(()) } else { Err(Failure::unequal("the members of wall A's node in the roster a writer of wall B read", &0_i32, &counted(&yours)).within("WON")) }
    })
}

#[test]
fn isolated_a_count_through_a_writer_of_wall_b_counts_the_rows_of_wall_b_alone() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let (one, two, three) = (rig.stock("one", 1)?, rig.stock("two", 2)?, rig.stock("three", 3)?);
        rig.a.does(rig.a.command("starts three stocks")?.starting(one).starting(two).starting(three), "three stocks of wall A").await?;
        rig.b.does(rig.b.command("starts a stock")?.starting(rig.stock("b's", 1)?), "a stock of wall B").await?;
        let read = engine::read::Read::<Start<base::mark::Read>>::of()?;
        let (in_a, in_b) = (rig.walls.count(&rig.a.writer, &read).await?, rig.walls.count(&rig.b.writer, &read).await?);
        let (held_a, held_b) = (rig.units(&rig.a).await?, rig.units(&rig.b).await?);
        support::say!("units counted: wall A {in_a} of {held_a} read, wall B {in_b} of {held_b} read");
        if usize::try_from(in_a)? != held_a || usize::try_from(in_b)? != held_b || held_a == held_b {
            return Err(Failure::unequal("the counts of wall A and of wall B, each its own units and not the other's", &(held_a, held_b), &(in_a, in_b)).within("WON"));
        }
        Ok(())
    })
}

#[test]
fn isolated_a_command_of_wall_b_that_read_a_version_of_wall_a_is_refused_as_moved() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("read in a", 1)?;
        rig.a.does(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let versions: Vec<VersionRow<base::mark::Read>> = crate::rig::rows(&rig.walls, &rig.a.writer).await?;
        let version = versions.iter().find(|row| row.unit() == stock.unit()).ok_or_else(|| Failure::missing("version of wall A's stock", &stock.unit()))?;
        let own = rig.a.writer.apply(rig.a.command("an act of wall A that read its own stock")?.starting(rig.stock("beside", 2)?).reading(version)).await;
        let _done = crate::rig::applied(own, "an act that read the version of its own wall's unit")?;
        let attack = rig.b.writer.apply(rig.b.command("an act of wall B that read a unit of wall A")?.starting(rig.stock("beside", 3)?).reading(version)).await;
        let code = refusal_code(&attack, "WON: an act of wall B that read a version of a unit of wall A was not refused")?;
        if code == "JG1390" { Ok(()) } else { Err(Failure::unequal("the refusal's code of an act that read another wall's unit (what the command read has moved on)", "JG1390", code)) }
    })
}
