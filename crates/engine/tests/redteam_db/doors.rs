//! The act and its trace (promises 7 and 10; design.md 4.2: "one operation at any level is one act"; section 11: "writer dies mid-batch:
//! nothing committed"; founder-rulings.md#transaction, "a refusal is a transaction"). A developer with a valid key sends acts the
//! engine's one door is built to take one operation at a time: two operations in one act, and acts whose caller stops waiting for the
//! answer. Each ends as a record or as nothing, never as half of one.

use crate::rig::{Rig, run, shown};
use engine::command::Command;
use engine::outcome::Outcome;

/// The outcome must be an unproven act with the code `code`.
fn unproven(got: &Result<Outcome, engine::refusal::Refusal>, code: &str, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Unproven(refusal)) if refusal.code() == code => Ok(()),
        other => Err(format!("{what}: want an unproven act with {code}, got {}", crate::rig::said(other))),
    }
}

#[test]
fn atomic_an_act_of_two_operations_is_unproven_whichever_two_and_writes_nothing() -> Result<(), String> {
    run(4, async {
        let rig = Rig::open().await?;
        let wall = &rig.a;
        let (stock, fund, other) = (rig.stock("one", 1)?, rig.fund()?, rig.stock("two", 2)?);
        wall.does(wall.command("starts a stock and a fund")?.starting(stock.clone()).starting(fund.clone()), "a stock and a fund").await?;
        let gift = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 10)?;
        let again = rig.legs((fund.unit(), &rig.kinds.fund), (stock.unit(), &rig.kinds.stock), 5)?;
        let (units, transactions) = (rig.units(wall).await?, rig.transactions(wall).await?);
        let start_and_pay = wall.moving("starts a stock and moves value in one act", vec![gift.clone()])?.starting(other.clone());
        unproven(&wall.writer.apply(start_and_pay).await, "JG419", "a start and a path in one act")?;
        let start_and_state = wall.command("starts a stock and states a fact of another in one act")?.starting(other.clone()).changing(engine::command::Changing::new(stock.unit()).stating(rig.attrs.stated("open")?));
        unproven(&wall.writer.apply(start_and_state).await, "JG419", "a start and a change in one act")?;
        let pay_and_state = wall.moving("moves value and states a fact in one act", vec![again])?.changing(engine::command::Changing::new(stock.unit()).stating(rig.attrs.stated("open")?));
        unproven(&wall.writer.apply(pay_and_state).await, "JG419", "a path and a change in one act")?;
        let after = (rig.units(wall).await?, rig.transactions(wall).await?);
        if after != (units, transactions) {
            return Err(format!("WON: three acts of two operations left {} units (was {units}) and {} transactions (was {transactions})", after.0, after.1));
        }
        wall.does(wall.moving("the good case: one operation, the path alone", vec![gift])?, "a path alone").await?;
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
