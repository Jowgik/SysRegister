//! The act and its trace (promises 7 and 10; design.md 4.2: "one act carries one operation or a mixed set of unit primitives";
//! section 11: "writer dies mid-batch: nothing committed"; founder-rulings.md#transaction, "a refusal is a transaction"). A
//! developer with a valid key sends acts the engine's one door takes whole: mixed acts of several operations, and acts whose
//! caller stops waiting for the answer. Each ends as a record or as nothing, never as half of one.

use crate::rig::{Rig, run, shown};
use engine::command::{Changing, Command};

#[test]
fn atomic_a_mixed_act_applies_whole_and_a_refused_one_writes_nothing() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (stock, fund) = (rig.stock("one", 1)?, rig.fund()?);
        wall.does(wall.command("starts a stock and a fund")?.starting(stock.clone()).starting(fund.clone()), "a stock and a fund").await?;
        let gift = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 10)?;
        let again = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 5)?;
        let (units, transactions) = (rig.units(wall).await?, rig.transactions(wall).await?);
        wall.does(wall.moving("starts a stock and moves value in one act", vec![gift])?.starting(rig.stock("two", 2)?), "a start and a path in one act").await?;
        wall.does(wall.command("starts a stock and states a fact of another in one act")?.starting(rig.stock("three", 3)?).changing(Changing::new(stock.unit()).stating(rig.attrs.stated("open")?)), "a start and a change in one act").await?;
        wall.does(wall.moving("moves value and states a fact in one act", vec![again])?.starting(rig.stock("four", 4)?).changing(Changing::new(stock.unit()).stating(rig.attrs.stated("closed")?)), "a path and a change in one act").await?;
        let after = (rig.units(wall).await?, rig.transactions(wall).await?);
        let want_units = units.checked_add(3).ok_or_else(|| String::from("a count past usize"))?;
        let want_transactions = transactions.checked_add(3).ok_or_else(|| String::from("a count past usize"))?;
        if after != (want_units, want_transactions) {
            return Err(format!("WON: three mixed acts left {} units and {} transactions, want {want_units} and {want_transactions}", after.0, after.1));
        }
        if rig.state_of(wall, stock.unit()).await? != "closed" {
            return Err(String::from("the mixed act did not move the stock to its state closed"));
        }
        // A mixed act with one refused part leaves nothing: the stock may not owe, and a start beside the overdraw writes no unit.
        let overdraw = record::path::Move::declared(rig.attrs.measure, base::amount::parse_minor(100).map_err(shown)?, stock.unit(), fund.unit()).map_err(shown)?;
        let before = rig.units(wall).await?;
        wall.refuses(wall.moving("starts a stock and overdraws another in one act", vec![overdraw])?.starting(rig.stock("five", 5)?), "JG312", "a mixed act with one refused path part").await?;
        if rig.units(wall).await? != before {
            return Err(String::from("WON: a refused mixed act wrote the unit it started beside the refused path"));
        }
        rig.audit(wall).await
    })
}

#[test]
fn audited_acts_whose_callers_stopped_waiting_are_applied_all_the_same_and_counted_as_unheard() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let units = rig.units(wall).await?;
        for at in 0..20 {
            let started: Command = wall.command("starts a stock whose caller leaves")?.starting(rig.stock("unheard", at)?);
            let heard = wall.writer.submit(started).await.map_err(shown)?;
            drop(heard);
        }
        let probe = wall.writer.apply(wall.command("a caller that waits")?.starting(rig.stock("heard", 1)?)).await;
        let _done = crate::rig::applied(probe, "the caller that waits")?;
        let held = rig.units(wall).await?;
        let want = units.checked_add(21).ok_or_else(|| String::from("a count at its end"))?;
        if held != want {
            return Err(format!("WON: twenty acts whose callers stopped waiting were not all written: {held} units, want {want}"));
        }
        let unheard = wall.writer.close().await.map_err(shown)?;
        println!("answers nobody waited for: {unheard}");
        if unheard != 20 {
            return Err(format!("the writer counts {unheard} answers nobody heard, want 20"));
        }
        Ok(())
    })
}
