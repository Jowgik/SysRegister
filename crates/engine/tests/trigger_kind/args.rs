//! The bars of a fired act that takes its arguments from facts of the unit it acts on (founder, 2026-11-19: "yes. build it and run
//! the bars"): the trigger kind's call names an operation kind and, for each of its parameters, the attribute of the followed kind
//! whose fact supplies it; at a firing the writer reads each of those facts of the unit as it stands and calls the operation with
//! them. The scene is the pay day: the kind "pay day" is Scheduled every second, follows the kind of the units it pays (the stand-in
//! of "worker" is the order kind of the other checks, and its `worth` fact is the stand-in of `daily_rate`), and calls the operation
//! "stamp" (the stand-in of `post salary(amount)`), whose one parameter `worth` is sourced from the unit's worth; the act states
//! the amount as the unit's receipt. Mutant and privacy are out and compatibility is N/A before a first release.

use support::CausedBy as _;
use support::StartedBy as _;
use crate::shared::{applied, fired, headers, ok, receipts, rows, run, triggers, Automated, STAMP};
use crate::shop::{order, plus, now, shop, shop_on, wait_for, Shop, FAR, SECOND};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::timed::refusal::Refusal as TimedRefusal;
use record::fact::FactRow;
use record::state::VersionRow;
use support::failure::Failure;
use transaction::outcome::Outcome as Written;
use trigger::source::By;
use unit::shelf::Shelf;
use unit::triggers::{Call, Trigger};

/// A shop of `count` workers, the first agent's, the automation agent given authority; the rate of each worker as `rates` states it.
async fn workers(count: usize, rates: &[i64]) -> Result<Shop, Failure> {
    let shop = shop(count).await?;
    shop.gives().await?;
    for (at, rate) in rates.iter().enumerate() {
        ok(shop.writer.apply(shop.world.rated(order(&shop.orders, at)?, *rate)?).await, "states a rate")?;
    }
    Ok(shop)
}

/// The kind "pay day", every second from one second after the clock's now.
async fn pays_daily(shop: &Shop) -> Result<i64, Failure> {
    let first = plus(now(shop, order(&shop.orders, 0)?).await?, SECOND)?;
    ok(shop.writer.apply(shop.world.declares(shop.world.daily("pay day", STAMP, 1, first, SECOND)?).await?).await, "declares the pay day")?;
    Ok(first)
}

/// The firing the kind started for `unit` at its due time `due`.
async fn firing_at(shop: &Shop, unit: Uuid, due: i64) -> Result<trigger::Trigger<base::mark::Read>, Failure> {
    fired(&shop.lane.walls, &shop.writer).await?.into_iter().find(|row| row.caused_by().map(trigger::source::Caused::by) == Some(By::TimeOn { due, node: unit })).ok_or_else(|| Failure::missing("firing for this unit at this time", &(unit, due)))
}

/// The command the record stores for the firing the kind started for `unit` at `due`.
fn stored_at(record: &Record, unit: Uuid, due: i64) -> Result<(Vec<u8>, engine::command::Command), Failure> {
    for held in record.acts().iter().flat_map(|act| act.stored()) {
        let command = engine::command::Command::decode(held)?;
        if command.initiated().is_some_and(|initiated| initiated.caused().by() == (By::TimeOn { due, node: unit })) {
            return Ok((held.to_vec(), command));
        }
    }
    Err(Failure::missing("stored firing for this unit at this time", &(unit, due)))
}

/// The receipts of worker `at`, sorted.
async fn paid(shop: &Shop, at: usize) -> Result<Vec<i64>, Failure> {
    receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, at)?).await
}

/// Wait until worker `at` holds `want` among its receipts (at most thirty seconds).
async fn waits_for(shop: &Shop, at: usize, want: i64) -> Result<(), Failure> {
    for _each in 0_i32..300_i32 {
        if paid(shop, at).await?.contains(&want) {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(Failure::missing("receipt of this number, stated by this worker in thirty seconds", &(want, at)))
}

#[test]
fn correct_the_pay_day_states_each_worker_its_own_rate_and_the_next_firing_states_a_changed_one() -> Result<(), Failure> {
    run(async {
        let shop = workers(2, &[500, 700]).await?;
        let _first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        waits_for(&shop, 1, 700).await?;
        ok(shop.writer.apply(shop.world.rated(order(&shop.orders, 0)?, 550)?).await, "worker A changes to 550")?;
        waits_for(&shop, 0, 550).await?;
        let (a, b) = (paid(&shop, 0).await?, paid(&shop, 1).await?);
        support::say!("pay day: worker A states {a:?}, worker B states {b:?}");
        if a == [500, 550] && b == [700] { Ok(()) } else { Err(Failure::unequal("the receipts of worker A and of worker B", &([500_i32, 550_i32], [700_i32]), &(a, b))) }
    })
}

#[test]
fn immutable_a_new_version_of_the_kind_leaves_the_firings_of_the_one_before_it_as_they_were() -> Result<(), Failure> {
    run(async {
        let shop = workers(1, &[500]).await?;
        let first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        let before: Vec<String> = triggers(&shop.lane.walls, &shop.writer).await?.iter().map(|row| format!("{row:?}")).collect();
        ok(shop.writer.apply(shop.world.rated(order(&shop.orders, 0)?, 600)?).await, "the rate changes")?;
        ok(shop.writer.apply(shop.world.declares(shop.world.daily("pay day", STAMP, 1, first, SECOND)?).await?).await, "declares version 2")?;
        waits_for(&shop, 0, 600).await?;
        let after: Vec<String> = triggers(&shop.lane.walls, &shop.writer).await?.iter().map(|row| format!("{row:?}")).collect();
        let versions: Vec<i64> = fired(&shop.lane.walls, &shop.writer).await?.iter().filter_map(|row| row.caused_by().map(trigger::source::Caused::version)).collect();
        if before.iter().all(|row| after.contains(row)) && versions.contains(&1) && versions.contains(&2) && paid(&shop, 0).await? == [500, 600] { Ok(()) } else { Err(Failure::unequal("the versions that fired, the receipts and the rows of the earlier firings", "1 and 2, [500, 600], every row as it was", &(versions, paid(&shop, 0).await?, before, after))) }
    })
}

#[test]
fn deterministic_a_replay_reads_the_same_fact_and_gives_the_same_act_and_rows() -> Result<(), Failure> {
    run(async {
        let shop = workers(2, &[500, 700]).await?;
        let _first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        waits_for(&shop, 1, 700).await?;
        ok(shop.writer.apply(shop.world.rated(order(&shop.orders, 1)?, 750)?).await, "worker B changes to 750")?;
        waits_for(&shop, 1, 750).await?;
        let record = Record::read(&shop.lane.walls, &shop.writer).await?;
        let other = shop.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::standing("difference of the replay from the record", &found)) }
    })
}

#[test]
fn ssot_the_kind_holds_attribute_ids_and_no_value_and_the_amount_has_one_home_the_units_fact() -> Result<(), Failure> {
    run(async {
        let shop = workers(1, &[500]).await?;
        let call = shop.world.call(STAMP, 1)?;
        let body = Trigger::new(unit::triggers::Origin::scheduled(crate::shared::ORDER, unit::triggers::Due::period(FAR, SECOND)?, call.clone())?);
        let (_shelf, held) = Shelf::<Trigger>::of(id::issue()).declared("pay day", body)?;
        let read = crate::shared::read_trigger(held.class().number(), "pay day", 1, &held.encoded())?;
        let encoded = held.encoded();
        let holds_no_value = !encoded.windows(8).any(|run| run == 500_i64.to_be_bytes()) && !encoded.windows(3).any(|run| run == b"500") && read.body().origin() == &unit::triggers::Origin::scheduled(crate::shared::ORDER, unit::triggers::Due::period(FAR, SECOND)?, call.clone())?;
        let sourced: Vec<(String, Uuid)> = call.sources().map(|(parameter, attribute)| (parameter.to_owned(), attribute)).collect();
        let _first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        for rate in [600, 650] {
            ok(shop.writer.apply(shop.world.rated(order(&shop.orders, 0)?, rate)?).await, "the rate changes")?;
            waits_for(&shop, 0, rate).await?;
        }
        let stated = paid(&shop, 0).await?;
        if holds_no_value && sourced == [(String::from("worth"), shop.world.worth)] && stated == [500, 600, 650] { Ok(()) } else { Err(Failure::unequal("that the kind holds no value, what it sources, and the receipts", &(true, ("worth", shop.world.worth), [500_i32, 600_i32, 650_i32]), &(holds_no_value, sourced, stated))) }
    })
}

#[test]
fn connected_the_act_traces_to_the_kind_the_due_time_the_unit_and_the_version_of_the_fact_it_read() -> Result<(), Failure> {
    run(async {
        let shop = workers(1, &[500]).await?;
        let first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        let unit = order(&shop.orders, 0)?;
        let one = &firing_at(&shop, unit, first).await?;
        let header = headers(&shop.lane.walls, &shop.writer).await?.into_iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", &one.id()))?;
        let versions: Vec<VersionRow<base::mark::Read>> = rows(&shop.lane.walls, &shop.writer, store::record::state::VersionColumn::Table).await?;
        let facts: Vec<FactRow<base::mark::Read>> = rows(&shop.lane.walls, &shop.writer, store::record::fact::FactColumn::Table).await?;
        let version_of = |tx: Uuid| versions.iter().find(|row| row.unit() == unit && row.tx() == tx).map(VersionRow::version);
        let fired_at = version_of(header.id()).ok_or_else(|| Failure::missing("version of the unit made by the firing", &header.id()))?;
        // The fact the firing read: the last worth the unit stated in a version before the firing's.
        let read = facts.iter().filter(|row| row.unit() == unit && row.attribute() == shop.world.worth).filter_map(|row| version_of(row.tx()).map(|at| (at, row))).filter(|(at, _row)| *at < fired_at).max_by_key(|(at, _row)| *at);
        let (read_at, row) = read.ok_or_else(|| Failure::missing("worth stated before the firing", &unit))?;
        let stated = facts.iter().find(|fact| fact.tx() == header.id() && fact.attribute() == shop.world.state).ok_or_else(|| Failure::missing("receipt stated by the firing", &header.id()))?;
        let names = one.caused_by().map(|caused| (caused.kind().to_owned(), caused.by())) == Some((String::from("pay day"), By::TimeOn { due: first, node: unit }));
        if names && read_at < fired_at && row.value() == stated.value() { Ok(()) } else { Err(Failure::unequal("that the firing names its cause, read a version before its own, and stated the value it read", &(true, "before", fired_at, row.value()), &(names, read_at, fired_at, stated.value()))) }
    })
}

#[test]
fn enforced_no_grant_is_refused_a_unit_without_the_fact_is_not_fired_and_a_stored_firing_on_it_is_refused_with_its_code_and_a_call_with_no_source_is_not_made() -> Result<(), Failure> {
    run(async {
        // The automation agent holds no grant: the firing is a recorded refusal.
        let lane = crate::shared::lane().await?;
        let (world, writer) = crate::shared::founded_on(&lane, engine::writer::Clock::Hand, Automated::Granting(Vec::new())).await?;
        let (_seed, pool, _authority, commands) = world.pool_and_authority(&|reason| world.command(reason, Vec::new()))?;
        for command in commands {
            ok(writer.apply(command).await, "the owner's pool")?;
        }
        let orders = crate::shared::stocked(&world, &writer, &pool, 1).await?;
        let due = plus(applied(writer.apply(world.lapses(order(&orders, 0)?, FAR)?).await, "the clock")?.time(), SECOND)?;
        ok(writer.apply(world.lapses(order(&orders, 0)?, due)?).await, "the order states when it lapses")?;
        ok(writer.apply(world.declares(world.expiring("pay day", STAMP, 1)?).await?).await, "declares the kind")?;
        for _each in 0_i32..300_i32 {
            if !fired(&lane.walls, &writer).await?.is_empty() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        let no_grant = headers(&lane.walls, &writer).await?.iter().any(|header| header.outcome() == Written::Refused(Cause::Node(node::refusal::Refusal::NotGranted)));
        // A worker without the fact is not fired for, and a stored firing aimed at it is refused with its code.
        let shop = workers(1, &[500]).await?;
        let bare = shop.world.bare_order()?;
        for command in shop.world.starts(&shop.pool, std::slice::from_ref(&bare))? {
            ok(shop.writer.apply(command).await, "a worker without a rate")?;
        }
        let first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        let record = Record::read(&shop.lane.walls, &shop.writer).await?;
        let (held, _command) = stored_at(&record, order(&shop.orders, 0)?, first)?;
        let (from, to) = (order(&shop.orders, 0)?, bare.unit());
        let mut forged = held;
        let mut at = 0;
        while let Some(found) = forged.get(at..).and_then(|rest| rest.windows(16).position(|window| window == from.as_bytes())) {
            let start = plus(i64::try_from(at)?, i64::try_from(found)?)?;
            let (start, end) = (usize::try_from(start)?, usize::try_from(plus(start, 16)?)?);
            let _removed: Vec<u8> = forged.splice(start..end, to.as_bytes().iter().copied()).collect();
            at = end;
        }
        let missing = match shop.writer.apply(engine::command::Command::decode(&forged)?).await {
            Err(Refusal::Timed(TimedRefusal::CauseNotNextDue)) => true,
            other => return Err(Failure::unrefused(&TimedRefusal::CauseNotNextDue, &other).within("a stored firing on a unit with no due time")),
        };
        let fired_for_bare = receipts(&shop.lane.walls, &shop.writer, &shop.world, bare.unit()).await?;
        let code = TimedRefusal::CauseNotNextDue.code();
        // A call sources at least one parameter, each once, and states a sourced one.
        let none = Call::new("stamp", 1, id::issue(), "worth", &[]);
        let twice = Call::new("stamp", 1, id::issue(), "worth", &[("worth", id::issue()), ("worth", id::issue())]);
        let unknown = Call::new("stamp", 1, id::issue(), "amount", &[("worth", id::issue())]);
        if no_grant && missing && fired_for_bare.is_empty() && none == Err(unit::refusal::Refusal::Unsatisfiable) && twice == Err(unit::refusal::Refusal::ParameterRepeated) && unknown == Err(unit::refusal::Refusal::ParameterUnknown) {
            support::say!("enforced: a missing fact is refused with {code}");
            Ok(())
        } else {
            Err(Failure::unequal(
                "that no grant and a missing fact are refused, the receipts of the bare unit, and a call with no source, a source twice and an unsourced parameter",
                &(true, true, "none", unit::refusal::Refusal::Unsatisfiable, unit::refusal::Refusal::ParameterRepeated, unit::refusal::Refusal::ParameterUnknown),
                &(no_grant, missing, fired_for_bare, none, twice, unknown),
            ))
        }
    })
}

#[test]
fn atomic_a_firing_the_wall_refuses_leaves_the_others_and_the_units_as_they_were() -> Result<(), Failure> {
    run(async {
        // Worker C's rate is more than the receipt may hold: its firing is refused; A's and B's are written, and C's rate is as stated.
        let shop = workers(3, &[500, 700, 2_000_000]).await?;
        let _first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        waits_for(&shop, 1, 700).await?;
        let refused = headers(&shop.lane.walls, &shop.writer).await?.iter().filter(|header| matches!(header.outcome(), Written::Refused(_))).count();
        let (c, facts): (Vec<i64>, Vec<FactRow<base::mark::Read>>) = (paid(&shop, 2).await?, rows(&shop.lane.walls, &shop.writer, store::record::fact::FactColumn::Table).await?);
        let third = order(&shop.orders, 2)?;
        let rate_kept = facts.iter().any(|row| row.unit() == third && row.attribute() == shop.world.worth);
        if refused >= 1 && c.is_empty() && rate_kept { Ok(()) } else { Err(Failure::unequal("the refused acts, the receipts of worker C and that its rate is kept", "one or more, none, true", &(refused, c, rate_kept))) }
    })
}

#[test]
fn isolated_the_firing_in_one_wall_reads_only_its_own_units_facts() -> Result<(), Failure> {
    run(async {
        let lane = crate::shared::lane().await?;
        let a = shop_on(lane.clone(), 1).await?;
        let b = shop_on(lane, 1).await?;
        for (shop, rate) in [(&a, 500), (&b, 900)] {
            shop.gives().await?;
            ok(shop.writer.apply(shop.world.rated(order(&shop.orders, 0)?, rate)?).await, "states a rate")?;
        }
        let _first = pays_daily(&a).await?;
        waits_for(&a, 0, 500).await?;
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
        let (in_a, in_b) = (paid(&a, 0).await?, paid(&b, 0).await?);
        if in_a == [500] && in_b.is_empty() && fired(&b.lane.walls, &b.writer).await?.is_empty() { Ok(()) } else { Err(Failure::unequal("the receipts in wall A and in wall B, wall B with no firing", "[500] and none", &(in_a, in_b))) }
    })
}

#[test]
fn concurrent_a_rate_changed_in_the_same_batch_is_read_in_order_by_the_firing_of_each_change() -> Result<(), Failure> {
    run(async {
        let shop = workers(1, &[]).await?;
        shop.follows().await?;
        let unit = order(&shop.orders, 0)?;
        let rates: Vec<i64> = (101..109).collect();
        let mut asks = Vec::new();
        for rate in &rates {
            let (asking, command) = (shop.writer.clone(), shop.world.rated(unit, *rate)?);
            asks.push(tokio::spawn(async move { asking.apply(command).await }));
        }
        for ask in asks {
            let _done = applied(ask.await?, "a concurrent change of the rate")?;
        }
        let (firings, stated) = (fired(&shop.lane.walls, &shop.writer).await?.len(), paid(&shop, 0).await?);
        if firings == 8 && stated == rates { Ok(()) } else { Err(Failure::unequal("the firings and what they stated, each change read by its own firing", &(8_i32, rates), &(firings, stated))) }
    })
}

#[test]
fn audited_the_act_names_the_agent_the_kind_the_due_time_the_unit_and_the_amount_it_stated() -> Result<(), Failure> {
    run(async {
        let shop = workers(1, &[500]).await?;
        let first = pays_daily(&shop).await?;
        waits_for(&shop, 0, 500).await?;
        let one = &firing_at(&shop, order(&shop.orders, 0)?, first).await?;
        let caused = one.caused_by().ok_or_else(|| Failure::missing("cause of the firing", &one.id()))?;
        let names = one.agent() == shop.world.automation()? && caused.kind() == "pay day" && caused.version() == 1 && caused.by() == (By::TimeOn { due: first, node: order(&shop.orders, 0)? });
        let record = Record::read(&shop.lane.walls, &shop.writer).await?;
        let (_held, stored) = stored_at(&record, order(&shop.orders, 0)?, first)?;
        let called = matches!(stored.call_made(), engine::command::Realized::Kind(made) if made.name() == STAMP && made.version() == 1 && made.arguments() == [(String::from("worth"), base::fact::FactValue::number(500))]);
        if names && called { Ok(()) } else { Err(Failure::unequal("that the act names its agent and cause, and that the stored command calls the stamp operation with the amount read, 500", &(true, true), &(names, called))) }
    })
}

#[test]
fn load_the_time_per_act_is_printed_for_sixty_four_workers_due_at_one_time() -> Result<(), Failure> {
    run(async {
        let shop = shop(64).await?;
        shop.gives().await?;
        for at in 0..64 {
            ok(shop.writer.apply(shop.world.rated(order(&shop.orders, at)?, 100 + i64::try_from(at)?)?).await, "states a rate")?;
        }
        let due = plus(now(&shop, order(&shop.orders, 0)?).await?, SECOND)?;
        for at in 0..64 {
            ok(shop.writer.apply(shop.world.lapses(order(&shop.orders, at)?, due)?).await, "states when it is due")?;
        }
        ok(shop.writer.apply(shop.world.declares(shop.world.expiring("pay day", STAMP, 1)?).await?).await, "declares the kind")?;
        tokio::time::sleep(std::time::Duration::from_micros(u64::try_from(SECOND)?)).await;
        let began = std::time::Instant::now();
        wait_for(&shop, 64).await?;
        let elapsed = began.elapsed();
        let firings = fired(&shop.lane.walls, &shop.writer).await?.len();
        support::say!("load: {firings} acts for 64 workers due at one time within {elapsed:?} of the due time, each stating its own rate");
        if firings == 64 { Ok(()) } else { Err(Failure::unequal("the firings", &64_i32, &firings)) }
    })
}
