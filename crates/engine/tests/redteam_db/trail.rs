//! Determinism and audit of a wall's record (promises 2 and 10; design.md section 9: "the determinism check runs every stored command
//! again, in sequence, at its recorded time and under its recorded versions, and compares the rows and roots it makes with the
//! stored ones; a difference is a finding with its act"). A developer makes the wall's life the way a product's is: callers racing,
//! some of their acts refused, a key begun for the next year. The record of that wall is read and run again on a second database
//! under the same wall keys, and must name no difference.

use crate::rig::{Rig, applied_count, raced, refusal_codes, run};
use engine::command::{Changing, Command, Starting};
use engine::recorded::Record;
use support::failure::Failure;
use base::id;
use trigger::key::{KeyNamed, OriginKey};

/// The record of `wall` run again on a second database under the same wall keys: the differences it names.
async fn rerun(rig: &Rig, wall: &crate::rig::Wall) -> Result<Vec<engine::recorded::Finding>, Failure> {
    let record = Record::read(&rig.walls, &wall.writer).await?;
    let (other, _url, _keys) = fixture::lane::fresh_with(16, std::sync::Arc::clone(&rig.keys), fixture::lane::unsigned()).await?;
    Ok(record.check(&other).await?)
}

#[test]
fn deterministic_a_wall_that_took_applied_and_refused_acts_from_sixteen_racing_callers_runs_again_with_no_difference() -> Result<(), Failure> {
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
        for _caller in 0_i32..5_i32 {
            commands.push(wall.command("closes a draft stock, a step the kind never named")?.changing(Changing::new(stock.unit()).stating(rig.attrs.stated("closed")?)));
        }
        for _caller in 0_i32..5_i32 {
            let over = rig.legs((stock.unit(), &rig.kinds.stock), (fund.unit(), &rig.kinds.fund), 41)?;
            commands.push(wall.moving("pays 41 of 40", vec![over.clone()])?);
        }
        let answers = raced(wall, commands).await?;
        let (made, refusals) = (applied_count(&answers), refusal_codes(&answers));
        support::say!("sixteen racing callers: {made} applied, refusals {refusals:?}");
        if made != 6 || refusals.len() != 10 {
            return Err(Failure::unequal("the acts of sixteen racing callers", "6 applied and 10 refused", &(made, refusals)));
        }
        rig.audit(wall).await?;
        let net = rig.held_in_all(wall).await?;
        if net != 0 {
            return Err(Failure::unequal("the sum of the raced wall's holdings in the measure, each act summing to zero", &0, &net).within("WON"));
        }
        let differences = rerun(&rig, wall).await?;
        if differences.is_empty() { Ok(()) } else { Err(Failure::standing("difference of the raced wall's record run again", &differences).within("WON")) }
    })
}

#[test]
fn ssot_a_writer_opened_again_from_the_store_decides_every_edge_as_the_writer_that_wrote_it_did() -> Result<(), Failure> {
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
        let _unheard = wall.writer.close().await?;
        let second = fixture::lane::connect(&rig.url, 16, std::sync::Arc::clone(&rig.keys)).await?;
        let again = second.open(&header, engine::writer::Clock::System).await?;
        let (blocked, restored) = (again.held().await?, again.restore().await?);
        if !blocked.is_empty() || !restored.is_empty() {
            return Err(Failure::unequal("the units a writer opened again on an untouched wall holds out, and those it restores", "none", &(blocked, restored)).within("WON"));
        }
        crate::rig::refused(again.apply(wall.moving("pays 41 of 40, to the writer opened again", vec![over.clone()])?).await, "JG312", "the writer opened again refuses the same overdraw")?;
        let fourth = rig.stock("fourth", 4)?;
        let _started = crate::rig::applied(again.apply(wall.command("starts a fourth stock")?.starting(fourth.clone())).await, "a start by the writer opened again")?;
        crate::rig::refused(again.apply(wall.command("a draft stock joins the full team")?.joining(&fourth, &node)).await, "JG1216", "the writer opened again holds the team's count")?;
        crate::rig::refused(again.apply(rig.steps(wall, steady.unit(), "closed")?).await, "JG1250", "the writer opened again holds the state steps of the kind")?;
        let pay = rig.legs((held.unit(), &rig.kinds.stock), (fund.unit(), &rig.kinds.fund), 40)?;
        let _paid = crate::rig::applied(again.apply(wall.moving("pays 40 of 40", vec![pay])?).await, "the whole holding, paid by the writer opened again")?;
        let report = second.verify(&again, &seal::publish::Publication::Nothing).await?;
        if report.findings().is_empty() { Ok(()) } else { Err(Failure::standing("finding of the audit after the writer opened again", report.findings())) }
    })
}

#[test]
fn concurrent_one_caller_that_sends_a_unit_and_its_change_without_waiting_has_them_applied_in_the_order_it_sent() -> Result<(), Failure> {
    run(8, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let mut heard = Vec::new();
        for at in 0..20 {
            let stock = rig.stock("pipelined", at)?;
            heard.push(wall.writer.submit(wall.command("starts a stock")?.starting(stock.clone())).await?);
            heard.push(wall.writer.submit(rig.steps(wall, stock.unit(), "open")?).await?);
        }
        let mut answers = Vec::new();
        for waiting in heard {
            answers.push(waiting.await.map_err(|lost| Failure::unequal("what the writer tells a caller that waits", "an outcome", &lost))?);
        }
        let made = applied_count(&answers);
        support::say!("forty acts sent without waiting: {made} applied, refusals {:?}", refusal_codes(&answers));
        if made != 40 {
            return Err(Failure::unequal("the acts applied of twenty starts, each sent before its change", &40, &(made, refusal_codes(&answers))).within("WON"));
        }
        rig.audit(wall).await
    })
}

#[test]
fn deterministic_a_wall_recovered_from_its_stored_changes_alone_names_no_difference_after_every_kind_of_act() -> Result<(), Failure> {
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
        let record = Record::read(&rig.walls, &wall.writer).await?;
        let (recovery, differences) = record.recover()?;
        support::say!("recovery: {} acts, {} units, {} differences", recovery.acts(), recovery.units(), differences.len());
        if differences.is_empty() { Ok(()) } else { Err(Failure::standing("difference of the wall's stored changes applied to an empty tree", &differences).within("WON")) }
    })
}

// Defects row 46: the determinism check runs a wall that began a second key by a command.

#[test]
fn deterministic_the_record_of_a_wall_that_began_a_second_key_is_run_again_with_no_difference() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let (wall, control) = (&rig.a, &rig.b);
        control.does(control.command("a real act")?.starting(rig.stock("control", 1)?), "an act of the control wall").await?;
        let control_found = rerun(&rig, control).await.map_err(|failure| failure.within("the control wall, which began no key"))?;
        if !control_found.is_empty() {
            return Err(Failure::standing("difference of the control wall, which began no key", &control_found));
        }
        let second = OriginKey::new(|named| match named { KeyNamed::Origin => wall.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => wall.agent }, &[0x33_u8; 32])?;
        wall.does(wall.command("begins the key of the next year")?.beginning_key(second.public()), "a second key of the first agent").await?;
        wall.does(wall.command("a real act")?.starting(rig.stock("after", 1)?), "an act after the second key").await?;
        match rerun(&rig, wall).await {
            Ok(found) if found.is_empty() => Ok(()),
            Ok(found) => Err(Failure::standing("difference of the record of a wall that began a second key", &found).within("WON")),
            Err(failure) => Err(failure.within("WON: the determinism check cannot run on a wall that began a second key")),
        }
    })
}
