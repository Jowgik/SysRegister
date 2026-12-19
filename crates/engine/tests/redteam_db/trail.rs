//! Determinism and audit of a wall's record (promises 2 and 10; design.md section 9: "the determinism check runs every stored command
//! again, in sequence, at its recorded time and under its recorded versions, and compares the rows and roots it makes with the
//! stored ones; a difference is a finding with its act"). A developer makes the wall's life the way a product's is: callers racing,
//! some of their acts refused, a key begun for the next year. The record of that wall is read and run again on a second database
//! under the same wall keys, and must name no difference.

use crate::rig::{Rig, applied_count, raced, refusal_codes, run, shown};
use engine::command::{Changing, Command, Starting};
use engine::recorded::Record;
use base::id;
use trigger::key::{KeyNamed, OriginKey};

/// The record of `wall` run again on a second database under the same wall keys: the differences it names.
async fn rerun(rig: &Rig, wall: &crate::rig::Wall) -> Result<Vec<engine::recorded::Finding>, String> {
    let record = Record::read(&rig.walls, &wall.writer).await.map_err(shown)?;
    let (other, _url, _keys) = fixture::lane::fresh_with(16, std::sync::Arc::clone(&rig.keys), fixture::lane::unsigned()).await?;
    record.check(&other).await.map_err(shown)
}

#[test]
fn deterministic_a_wall_that_took_applied_and_refused_acts_from_sixteen_racing_callers_runs_again_with_no_difference() -> Result<(), String> {
    run(8, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (stock, fund) = (rig.stock("held", 1)?, rig.fund()?);
        wall.does(wall.command("starts a stock and a fund")?.starting(stock.clone()).starting(fund.clone()), "a stock and a fund").await?;
        let gift = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 40)?;
        wall.does(wall.moving("the fund gives the stock 40", vec![gift])?, "40 to the stock").await?;
        let mut commands: Vec<Command> = Vec::new();
        for at in 0..6 {
            commands.push(wall.command("starts a stock")?.starting(rig.stock("racer", at)?));
        }
        for _caller in 0..5 {
            commands.push(wall.command("closes a draft stock, a step the kind never named")?.changing(Changing::new(stock.unit()).stating(rig.attrs.stated("closed")?)));
        }
        for _caller in 0..5 {
            let over = rig.legs((stock.unit(), &rig.kinds.stock), (fund.unit(), &rig.kinds.fund), 41)?;
            commands.push(wall.moving("pays 41 of 40", vec![over.clone()])?);
        }
        let answers = raced(wall, commands).await?;
        let (made, refusals) = (applied_count(&answers), refusal_codes(&answers));
        println!("sixteen racing callers: {made} applied, refusals {refusals:?}");
        if made != 6 || refusals.len() != 10 {
            return Err(format!("sixteen racing callers: want 6 applied and 10 refused, got {made} applied and {refusals:?}"));
        }
        rig.audit(wall).await?;
        let net = rig.held_in_all(wall).await?;
        if net != 0 {
            return Err(format!("WON: the holdings of the raced wall sum to {net} in the measure; each act sums to zero, so the wall must"));
        }
        let found = rerun(&rig, wall).await?;
        if found.is_empty() { Ok(()) } else { Err(format!("WON: the record of the raced wall names {} differences when run again: {found:?}", found.len())) }
    })
}

#[test]
fn ssot_a_writer_opened_again_from_the_store_decides_every_edge_as_the_writer_that_wrote_it_did() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (held, steady, other, fund): (Starting, Starting, Starting, Starting) = (rig.stock("held", 1)?, rig.stock("steady", 2)?, rig.stock("other", 3)?, rig.fund()?);
        wall.does(wall.command("starts four units")?.starting(held.clone()).starting(steady.clone()).starting(other.clone()).starting(fund.clone()), "four units").await?;
        let gift = rig.legs((fund.unit(), &rig.kinds.fund), (held.unit(), &rig.kinds.stock), 40)?;
        wall.does(wall.moving("the fund gives the stock 40", vec![gift])?, "40 to the stock").await?;
        wall.does(rig.steps(wall, held.unit(), "open")?, "the stock opens").await?;
        let (begin, node) = rig.begins(wall, &rig.kinds.team, &[&steady, &other], "open")?;
        wall.does(begin, "a team of two draft members, which holds at most two").await?;
        let over = rig.legs((held.unit(), &rig.kinds.stock), (fund.unit(), &rig.kinds.fund), 41)?;
        wall.refuses(wall.moving("pays 41 of 40", vec![over.clone()])?, "JG312", "the writer that wrote the wall refuses the overdraw").await?;
        let header = fixture::lane::recorded(&rig.walls, &wall.writer).await?;
        let _unheard = wall.writer.close().await.map_err(shown)?;
        let second = fixture::lane::connect(&rig.url, 16, std::sync::Arc::clone(&rig.keys)).await?;
        let again = second.open(&header, engine::writer::Clock::System).await.map_err(shown)?;
        let (blocked, restored) = (again.held().await.map_err(shown)?, again.restore().await.map_err(shown)?);
        if !blocked.is_empty() || !restored.is_empty() {
            return Err(format!("WON: a writer opened again on a wall no row of which was touched holds units out: {blocked:?} {restored:?}"));
        }
        crate::rig::refused(again.apply(wall.moving("pays 41 of 40, to the writer opened again", vec![over.clone()])?).await, "JG312", "the writer opened again refuses the same overdraw")?;
        let fourth = rig.stock("fourth", 4)?;
        let _started = crate::rig::applied(again.apply(wall.command("starts a fourth stock")?.starting(fourth.clone())).await, "a start by the writer opened again")?;
        crate::rig::refused(again.apply(wall.command("a draft stock joins the full team")?.joining(&fourth, &node)).await, "JG1216", "the writer opened again holds the team's count")?;
        crate::rig::refused(again.apply(rig.steps(wall, steady.unit(), "closed")?).await, "JG1250", "the writer opened again holds the state steps of the kind")?;
        let pay = rig.legs((held.unit(), &rig.kinds.stock), (fund.unit(), &rig.kinds.fund), 40)?;
        let _paid = crate::rig::applied(again.apply(wall.moving("pays 40 of 40", vec![pay])?).await, "the whole holding, paid by the writer opened again")?;
        let report = second.verify(&again, &seal::publish::Publication::Nothing).await.map_err(shown)?;
        if report.findings().is_empty() { Ok(()) } else { Err(format!("the audit of the wall after the writer opened again names {} findings: {:?}", report.findings().len(), report.findings())) }
    })
}

#[test]
fn concurrent_one_caller_that_sends_a_unit_and_its_change_without_waiting_has_them_applied_in_the_order_it_sent() -> Result<(), String> {
    run(8, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let mut heard = Vec::new();
        for at in 0..20 {
            let stock = rig.stock("pipelined", at)?;
            heard.push(wall.writer.submit(wall.command("starts a stock")?.starting(stock.clone())).await.map_err(shown)?);
            heard.push(wall.writer.submit(rig.steps(wall, stock.unit(), "open")?).await.map_err(shown)?);
        }
        let mut answers = Vec::new();
        for waiting in heard {
            answers.push(waiting.await.map_err(shown)?);
        }
        let made = applied_count(&answers);
        println!("forty acts sent without waiting: {made} applied, refusals {:?}", refusal_codes(&answers));
        if made != 40 {
            return Err(format!("WON: a caller sent a start and its change in that order twenty times and {made} of forty acts were applied, refusals {:?}", refusal_codes(&answers)));
        }
        rig.audit(wall).await
    })
}

#[test]
fn deterministic_a_wall_recovered_from_its_stored_changes_alone_names_no_difference_after_every_kind_of_act() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (stock, fund): (Starting, Starting) = (rig.stock("same", 3)?, rig.fund()?);
        wall.does(wall.command("starts a stock and a fund")?.starting(stock.clone()).starting(fund.clone()), "a stock and a fund").await?;
        let gift = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 25)?;
        wall.does(wall.moving("the fund gives the stock 25", vec![gift])?, "25 to the stock").await?;
        wall.does(rig.steps(wall, stock.unit(), "open")?, "the stock opens").await?;
        let (begin, _node) = rig.begins(wall, &rig.kinds.team, &[&stock], "open")?;
        wall.does(begin, "a team of the stock").await?;
        let record = Record::read(&rig.walls, &wall.writer).await.map_err(shown)?;
        let (recovery, found) = record.recover().map_err(shown)?;
        println!("recovery: {} acts, {} units, {} differences", recovery.acts(), recovery.units(), found.len());
        if found.is_empty() { Ok(()) } else { Err(format!("WON: the wall's stored changes, applied to an empty tree, name {} differences: {found:?}", found.len())) }
    })
}

// Defects row 46: the determinism check runs a wall that began a second key by a command.

#[test]
fn deterministic_the_record_of_a_wall_that_began_a_second_key_is_run_again_with_no_difference() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, control) = (&rig.a, &rig.b);
        control.does(control.command("a real act")?.starting(rig.stock("control", 1)?), "an act of the control wall").await?;
        let control_found = rerun(&rig, control).await.map_err(|failure| format!("the control wall, which began no key: {failure}"))?;
        if !control_found.is_empty() {
            return Err(format!("the control wall, which began no key, names {} differences: {control_found:?}", control_found.len()));
        }
        let second = OriginKey::new(|named| match named { KeyNamed::Origin => wall.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => wall.agent }, &[0x33_u8; 32]).map_err(shown)?;
        wall.does(wall.command("begins the key of the next year")?.beginning_key(second.public()), "a second key of the first agent").await?;
        wall.does(wall.command("a real act")?.starting(rig.stock("after", 1)?), "an act after the second key").await?;
        match rerun(&rig, wall).await {
            Ok(found) if found.is_empty() => Ok(()),
            Ok(found) => Err(format!("WON: the record of a wall that began a second key names {} differences: {found:?}", found.len())),
            Err(failure) => Err(format!("WON: the determinism check cannot run on a wall that began a second key: {failure}")),
        }
    })
}
