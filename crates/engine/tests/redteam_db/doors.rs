//! The act and its trace (promises 7 and 10; design.md 4.2: "one act carries one operation or a mixed set of unit primitives";
//! section 11: "writer dies mid-batch: nothing committed"; founder-rulings.md#transaction, "a refusal is a transaction"). A
//! developer with a valid key sends acts the engine's one door takes whole: mixed acts of several operations, and acts whose
//! caller stops waiting for the answer. Each ends as a record or as nothing, never as half of one.

use crate::rig::{Rig, run};
use engine::command::{Changing, Command};
use support::failure::Failure;

#[test]
fn atomic_a_mixed_act_applies_whole_and_a_refused_one_writes_nothing() -> Result<(), Failure> {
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
        let want_units = units.checked_add(3).ok_or_else(|| Failure::overflow("a count three higher"))?;
        let want_transactions = transactions.checked_add(3).ok_or_else(|| Failure::overflow("a count three higher"))?;
        if after != (want_units, want_transactions) {
            return Err(Failure::unequal("the units and transactions after three mixed acts", &(want_units, want_transactions), &after).within("WON"));
        }
        let state = rig.state_of(wall, stock.unit()).await?;
        if state != "closed" {
            return Err(Failure::unequal("the state the mixed act moves the stock to", "closed", &state));
        }
        // A mixed act with one refused part leaves nothing: the stock may not owe, and a start beside the overdraw writes no unit.
        let overdraw = record::path::Move::declared(rig.attrs.measure, base::amount::parse_minor(100)?, stock.unit(), fund.unit())?;
        let before = rig.units(wall).await?;
        wall.refuses(wall.moving("starts a stock and overdraws another in one act", vec![overdraw])?.starting(rig.stock("five", 5)?), "JG312", "a mixed act with one refused path part").await?;
        let now = rig.units(wall).await?;
        if now != before {
            return Err(Failure::unequal("the units after a refused mixed act that starts one", &before, &now).within("WON"));
        }
        rig.audit(wall).await
    })
}

#[test]
fn audited_acts_whose_callers_stopped_waiting_are_applied_all_the_same_and_counted_as_unheard() -> Result<(), Failure> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let units = rig.units(wall).await?;
        for at in 0..20 {
            let started: Command = wall.command("starts a stock whose caller leaves")?.starting(rig.stock("unheard", at)?);
            let heard = wall.writer.submit(started).await?;
            drop(heard);
        }
        let probe = wall.writer.apply(wall.command("a caller that waits")?.starting(rig.stock("heard", 1)?)).await;
        let _done = crate::rig::applied(probe, "the caller that waits")?;
        let held = rig.units(wall).await?;
        let want = units.checked_add(21).ok_or_else(|| Failure::overflow("the count of units"))?;
        if held != want {
            return Err(Failure::unequal("the units after twenty acts whose callers stopped waiting", &want, &held).within("WON"));
        }
        let unheard = wall.writer.close().await?;
        support::say!("answers nobody waited for: {unheard}");
        if unheard != 20 {
            return Err(Failure::unequal("the answers nobody heard, as the writer counts them", &20, &unheard));
        }
        Ok(())
    })
}
