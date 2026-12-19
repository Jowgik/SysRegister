//! Isolation through the readers that are not `Walls::select` (promise 8; design.md section 12: "Isolated: wall on every key"; core-rules.md
//! bar 6: "another company reads and writes none of it"). The first red team asked `select` for another wall's rows. The engine has
//! four more readers a caller of wall B holds, each with a wall of its own to name: `current_facts`, `act_members`, `roster` and
//! `count`; and a command may name the version of a unit it read (`Reading`), which carries a wall of its own. A developer of wall B
//! hands each of them what only wall A holds. Each stands beside its good case: wall A reads its own.

use crate::rig::{Rig, refusal_code, run, shown};
use record::start::Start;
use record::state::VersionRow;

#[test]
fn isolated_the_facts_of_a_unit_of_wall_a_are_read_by_no_writer_of_wall_b() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("only in a", 7)?;
        rig.a.does(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let own = rig.walls.current_facts(&rig.a.writer, stock.unit()).await.map_err(shown)?;
        if own.is_empty() {
            return Err(String::from("wall A reads no fact of its own unit: the check below would pass for nothing"));
        }
        let theirs = rig.walls.current_facts(&rig.b.writer, stock.unit()).await.map_err(shown)?;
        if theirs.is_empty() { Ok(()) } else { Err(format!("WON: a writer of wall B read {} facts of a unit of wall A: {theirs:?}", theirs.len())) }
    })
}

#[test]
fn isolated_the_members_of_an_act_node_of_wall_a_are_read_by_no_writer_of_wall_b() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("only in a", 7)?;
        let act = rig.a.applies(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let act_node = fixture::lane::act_node(&rig.walls, &rig.a.writer, act.transaction()).await?.node();
        let own = rig.walls.act_members(&rig.a.writer, act_node).await.map_err(shown)?;
        if own.is_empty() {
            return Err(String::from("wall A reads no member of its own act node: the check below would pass for nothing"));
        }
        match rig.walls.act_members(&rig.b.writer, act_node).await {
            Err(refusal) => {
                println!("act members of another wall's act node: {refusal:?}");
                Ok(())
            }
            Ok(members) if members.is_empty() => Ok(()),
            Ok(members) => Err(format!("WON: a writer of wall B read the {} members of an act node of wall A: {members:?}", members.len())),
        }
    })
}

#[test]
fn isolated_the_roster_of_a_node_of_wall_a_is_read_empty_by_a_writer_of_wall_b() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (one, two) = (rig.stock("one", 1)?, rig.stock("two", 2)?);
        rig.a.does(rig.a.command("starts two stocks")?.starting(one.clone()).starting(two.clone()), "two stocks of wall A").await?;
        let (begin, node) = rig.begins(&rig.a, &rig.kinds.team, &[&one, &two], "open")?;
        rig.a.does(begin, "a team of two in wall A").await?;
        let own = rig.members_of(&rig.a, node.id()).await?;
        if own != 2 {
            return Err(format!("wall A reads {own} members of its own team, want 2: the check below would pass for nothing"));
        }
        let changes: Vec<node::change::Change<base::mark::Read>> = crate::rig::rows(&rig.walls, &rig.a.writer).await?;
        let pairs: Vec<(base::id::Uuid, node::member::Member)> = changes.iter().map(|change| (change.node(), change.member())).collect();
        let mine = rig.walls.roster(&rig.a.writer, &[node.id()], &pairs).await.map_err(shown)?;
        let yours = rig.walls.roster(&rig.b.writer, &[node.id()], &pairs).await.map_err(shown)?;
        let counted = |roster: &node::roster::Roster| match roster.members(node.id()) {
            node::roster::Joined::Ever(members) => members.len(),
            node::roster::Joined::Never => 0,
        };
        if counted(&mine) != 2 {
            return Err(format!("the roster of wall A holds {} members of its own team, want 2: the check below would pass for nothing", counted(&mine)));
        }
        if counted(&yours) == 0 { Ok(()) } else { Err(format!("WON: the roster read by a writer of wall B, asked for the node and the members of wall A, holds {} of them", counted(&yours))) }
    })
}

#[test]
fn isolated_a_count_through_a_writer_of_wall_b_counts_the_rows_of_wall_b_alone() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (one, two, three) = (rig.stock("one", 1)?, rig.stock("two", 2)?, rig.stock("three", 3)?);
        rig.a.does(rig.a.command("starts three stocks")?.starting(one).starting(two).starting(three), "three stocks of wall A").await?;
        rig.b.does(rig.b.command("starts a stock")?.starting(rig.stock("b's", 1)?), "a stock of wall B").await?;
        let read = engine::read::Read::<Start<base::mark::Read>>::of().map_err(shown)?;
        let (in_a, in_b) = (rig.walls.count(&rig.a.writer, &read).await.map_err(shown)?, rig.walls.count(&rig.b.writer, &read).await.map_err(shown)?);
        let (held_a, held_b) = (rig.units(&rig.a).await?, rig.units(&rig.b).await?);
        println!("units counted: wall A {in_a} of {held_a} read, wall B {in_b} of {held_b} read");
        if usize::try_from(in_a).map_err(shown)? != held_a || usize::try_from(in_b).map_err(shown)? != held_b || held_a == held_b {
            return Err(format!("WON: the count of wall A is {in_a} for {held_a} units and the count of wall B is {in_b} for {held_b} units"));
        }
        Ok(())
    })
}

#[test]
fn isolated_a_command_of_wall_b_that_read_a_version_of_wall_a_is_refused_as_moved() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let stock = rig.stock("read in a", 1)?;
        rig.a.does(rig.a.command("starts a stock")?.starting(stock.clone()), "a stock of wall A").await?;
        let versions: Vec<VersionRow<base::mark::Read>> = crate::rig::rows(&rig.walls, &rig.a.writer).await?;
        let version = versions.iter().find(|row| row.unit() == stock.unit()).ok_or_else(|| String::from("wall A holds no version of its stock"))?;
        let own = rig.a.writer.apply(rig.a.command("an act of wall A that read its own stock")?.starting(rig.stock("beside", 2)?).reading(version)).await;
        let _done = crate::rig::applied(own, "an act that read the version of its own wall's unit")?;
        let attack = rig.b.writer.apply(rig.b.command("an act of wall B that read a unit of wall A")?.starting(rig.stock("beside", 3)?).reading(version)).await;
        let code = refusal_code(&attack, "WON: an act of wall B that read a version of a unit of wall A was not refused")?;
        if code == "JG1390" { Ok(()) } else { Err(format!("an act that read another wall's unit is refused with {code}, want JG1390 (what the command read has moved on)")) }
    })
}
