//! The bars of a scheduled firing (core-rules.md), one check each, named by its bar, on the scene of `firing`: a wall with its first
//! agent and its automation agent (granted State by the founding act), orders of the first agent in a pool the automation agent has
//! authority over. A scheduled kind names the kind of the orders and a due time: the kind's own period (a daily posting on each
//! order) or a time each order states (an expiry at the time a held unit states). For each order whose due time has come and that the
//! kind has not fired for, the automation agent acts once, in the order of due time and then unit id. Mutant and privacy are out and
//! compatibility is N/A before a first release.

use support::CausedBy as _;
use support::StartedBy as _;
use crate::shared::{fired, headers, ok, applied, receipts, run, shop, stocked, triggers, Automated, Lane, World, STAMP};
use action::operation::{Called, Operation};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::Starting;
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::timed::refusal::Refusal as TimedRefusal;
use engine::writer::{Clock, Writer};
use node::refusal::Refusal as NodeRefusal;
use support::failure::Failure;
use transaction::outcome::Outcome as Written;
use trigger::source::By;
pub(crate) use fixture::shared::{FAR, SECOND, order, plus};

/// A wall that grants its automation agent State and holds `count` orders, no kind declared.
async fn holding(count: usize) -> Result<(Lane, World, Writer, Vec<Starting>), Failure> {
    let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
    let orders = stocked(&world, &writer, &pool, count).await?;
    Ok((lane, world, writer, orders))
}

/// The time of the writer's clock now: the time of an act that states of the order `unit` that it lapses far from now.
async fn now(world: &World, writer: &Writer, unit: Uuid) -> Result<i64, Failure> {
    Ok(applied(writer.apply(world.lapses(unit, FAR)?).await, "an order states a time far away")?.time())
}

/// Wait until the wall's record holds at least `total` firings (at most thirty seconds): the writer looks at its own clock every tenth
/// of a second, so no check asks for the acts, it reads the record.
async fn wait_for(lane: &Lane, writer: &Writer, total: usize) -> Result<(), Failure> {
    for _each in 0_i32..300_i32 {
        if fired(&lane.walls, writer).await?.len() >= total {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(Failure::missing("this many firings in thirty seconds", &total))
}

/// Wait until the wall's record holds the commands of at least `total` firings, applied, refused or repeated (at most thirty seconds).
/// A kind of the kind's own period states the same number each time, so each firing after the first of a unit changes nothing and is
/// a recorded refusal: it is held by its command, not by a trigger of its own.
async fn wait_for_commands(lane: &Lane, writer: &Writer, total: usize) -> Result<(), Failure> {
    for _each in 0_i32..300_i32 {
        let record = Record::read(&lane.walls, writer).await?;
        if sequence(&record)?.len() >= total {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(Failure::missing("this many firing commands in thirty seconds", &total))
}

/// Wait `micros` microseconds.
async fn wait(micros: i64) -> Result<(), Failure> {
    tokio::time::sleep(std::time::Duration::from_micros(u64::try_from(micros)?)).await;
    Ok(())
}

/// The (due time, unit) of every firing the record holds, in the order the wall wrote them.
fn sequence(record: &Record) -> Result<Vec<(i64, Uuid)>, Failure> {
    let mut held = Vec::new();
    for stored in record.acts().iter().flat_map(|act| act.stored()) {
        let command = engine::command::Command::decode(stored)?;
        if let Some(initiated) = command.initiated() {
            match initiated.caused().by() {
                By::TimeOn { due, node } => held.push((due, node)),
                By::Time(_due) => {}
                By::Act(_act) => {}
                By::ActOn { act: _act, unit: _unit } => {}
            }
        }
    }
    Ok(held)
}

/// `a` times `b`, refused when the product does not fit.
fn times(a: i64, b: i64) -> Result<i64, Failure> {
    a.checked_mul(b).ok_or_else(|| Failure::overflow("the product of two times").within(&(a, b)))
}

/// A wall with `count` orders, each stating that it lapses `gap` seconds after the one before it (the first `gap` seconds from now),
/// and the kind "lapse" that fires at the time each states. Returns the due time of each order.
async fn lapsing(count: usize, gap: i64) -> Result<(Lane, World, Writer, Vec<Starting>, Vec<i64>), Failure> {
    lapsing_worth(count, gap, 1).await
}

/// `lapsing`, the first order worth `worth` before the kind is declared (a firing states the unit's own fact).
async fn lapsing_worth(count: usize, gap: i64, worth: i64) -> Result<(Lane, World, Writer, Vec<Starting>, Vec<i64>), Failure> {
    let (lane, world, writer, orders) = holding(count).await?;
    if worth != 1 {
        ok(writer.apply(world.rated(order(&orders, 0)?, worth)?).await, "states the worth of the first order")?;
    }
    let base = now(&world, &writer, order(&orders, 0)?).await?;
    let mut dues = Vec::new();
    for at in 0..count {
        let due = plus(base, times(times(gap, SECOND)?, plus(i64::try_from(at)?, 1)?)?)?;
        ok(writer.apply(world.lapses(order(&orders, at)?, due)?).await, "an order states when it lapses")?;
        dues.push(due);
    }
    ok(writer.apply(world.declares(world.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind that fires at the time an order states")?;
    Ok((lane, world, writer, orders, dues))
}

#[test]
fn immutable_a_new_kind_version_leaves_the_firings_the_one_before_it_acted_as_they_were() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = holding(1).await?;
        let first = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
        ok(writer.apply(world.declares(world.daily("post", STAMP, 1, first, SECOND)?).await?).await, "declares the daily posting")?;
        wait_for(&lane, &writer, 1).await?;
        let before: Vec<String> = triggers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        ok(writer.apply(world.declares(world.daily("post", STAMP, 1, first, SECOND)?).await?).await, "declares version 2")?;
        for _each in 0_i32..300_i32 {
            if fired(&lane.walls, &writer).await?.iter().any(|row| row.caused_by().is_some_and(|caused| caused.version() == 2)) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        let after: Vec<String> = triggers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        let versions: Vec<i64> = fired(&lane.walls, &writer).await?.iter().filter_map(|row| row.caused_by().map(trigger::source::Caused::version)).collect();
        let _held = receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?;
        if before.iter().all(|row| after.contains(row)) && versions.contains(&1) && versions.contains(&2) { Ok(()) } else { Err(Failure::unequal("the versions that fired and the rows of the earlier firings", "1 and 2, every row as it was", &(versions, before, after))) }
    })
}

#[test]
fn deterministic_the_record_replays_to_the_same_rows_the_firings_included() -> Result<(), Failure> {
    run(async {
        let (lane, _world, writer, _orders, _dues) = lapsing(2, 1).await?;
        wait_for(&lane, &writer, 2).await?;
        let record = Record::read(&lane.walls, &writer).await?;
        let held = sequence(&record)?.len();
        if held != 2 {
            return Err(Failure::unequal("the firings the record holds", &2, &held));
        }
        let other = lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::standing("difference of the replay from the record", &found)) }
    })
}

#[test]
fn ssot_a_writer_started_again_reads_what_was_fired_from_the_record_and_fires_a_due_time_once() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders, again) = crate::shared::shared_orders(1).await?;
        let due = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
        ok(writer.apply(world.lapses(order(&orders, 0)?, due)?).await, "the order states when it lapses")?;
        ok(writer.apply(world.declares(world.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind")?;
        wait_for(&lane, &writer, 1).await?;
        let header = headers(&lane.walls, &writer).await?.into_iter().next().ok_or_else(|| Failure::missing("transaction", "the wall"))?;
        let _closed = writer.close().await?;
        let walls = again.walls(&lane).await?;
        let restarted = walls.open(&header, Clock::Hand).await?;
        wait(plus(SECOND, SECOND / 2)?).await?;
        let firings = fired(&walls, &restarted).await?;
        let agents: Vec<Uuid> = firings.iter().map(trigger::Trigger::agent).collect();
        if firings.len() == 1 && agents == [world.automation()?] { Ok(()) } else { Err(Failure::unequal("the agents of the firings after the restart", &[world.automation()?], &agents)) }
    })
}

#[test]
fn connected_the_fired_act_names_the_unit_and_the_due_time_it_was_started_for_and_has_its_trigger_its_transaction_and_its_act_node() -> Result<(), Failure> {
    run(async {
        let (lane, _world, writer, orders, dues) = lapsing(1, 1).await?;
        wait_for(&lane, &writer, 1).await?;
        let all = headers(&lane.walls, &writer).await?;
        let nodes: Vec<action::node::Row<Cause, base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let firings = fired(&lane.walls, &writer).await?;
        let [one] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let header = all.iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", &one.id()))?;
        let node = nodes.iter().any(|node| node.transaction() == header.id());
        let due = dues.first().copied().ok_or_else(|| Failure::missing("due time", &dues))?;
        let names = one.caused_by().map(trigger::source::Caused::by) == Some(By::TimeOn { due, node: order(&orders, 0)? });
        if node && names { Ok(()) } else { Err(Failure::unequal("that the firing has its act node, and that its cause names the unit and its due time", &(true, true), &(node, names))) }
    })
}

#[test]
fn correct_each_due_unit_fires_once_in_due_time_then_unit_order_a_unit_with_no_due_time_never_and_a_later_time_fires_again() -> Result<(), Failure> {
    run(async {
        // Three orders lapse one second apart; a fourth states nothing and is never due.
        let (lane, world, writer, orders, _dues) = lapsing_worth(3, 1, 4).await?;
        let _idle = world.order()?;
        wait_for(&lane, &writer, 3).await?;
        wait(plus(SECOND, SECOND / 2)?).await?;
        let record = Record::read(&lane.walls, &writer).await?;
        let held = sequence(&record)?;
        let mut ordered = held.clone();
        ordered.sort_unstable();
        let units: Vec<Uuid> = held.iter().map(|(_due, unit)| *unit).collect();
        let want: Vec<Uuid> = (0..3).map(|at| order(&orders, at)).collect::<Result<_, _>>()?;
        if held != ordered || units != want {
            return Err(Failure::unequal("the firings, each of the three units once, by due time", &(ordered, want), &held));
        }
        // An order that restates a later time is due again, once.
        let later = plus(now(&world, &writer, order(&orders, 3 - 1)?).await?, SECOND)?;
        ok(writer.apply(world.lapses(order(&orders, 0)?, later)?).await, "an order states a later time")?;
        wait_for(&lane, &writer, 4).await?;
        wait(plus(SECOND, SECOND / 2)?).await?;
        let count = fired(&lane.walls, &writer).await?.len();
        let stamped = receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?;
        if count == 4 && stamped == [4] { Ok(()) } else { Err(Failure::unequal("the firings and the receipts of the first order", &(4_i32, [4_i32]), &(count, stamped))) }
    })
}

#[test]
fn correct_a_daily_posting_fires_for_each_order_at_each_period_and_the_units_of_one_due_time_go_by_id() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = holding(3).await?;
        let first = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
        ok(writer.apply(world.declares(world.daily("post", STAMP, 1, first, SECOND)?).await?).await, "declares the daily posting")?;
        wait_for_commands(&lane, &writer, 6).await?;
        let record = Record::read(&lane.walls, &writer).await?;
        let held = sequence(&record)?;
        let mut ordered = held.clone();
        ordered.sort_unstable();
        let mut once = held.clone();
        once.dedup();
        let every = held.iter().take(3).map(|(_due, unit)| *unit).collect::<std::collections::BTreeSet<_>>().len() == 3;
        if held.get(..6) == ordered.get(..6) && once.len() == held.len() && every { Ok(()) } else { Err(Failure::unequal("the firings", "by due time then unit, no pair twice, the first three about three orders", &held)) }
    })
}

/// How many headers of the wall are refused by `cause`.
async fn refusals(lane: &Lane, writer: &Writer, cause: Cause) -> Result<usize, Failure> {
    Ok(headers(&lane.walls, writer).await?.iter().filter(|header| header.outcome() == Written::Refused(cause.clone())).count())
}

#[test]
fn enforced_a_firing_whose_agent_lacks_the_grant_is_refused_and_a_forged_cause_is_refused_and_a_wall_with_no_automation_agent_refuses_the_kind() -> Result<(), Failure> {
    run(async {
        // No grant stated at founding: the firing is a recorded refusal and the order does not move.
        let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(Vec::new())).await?;
        let orders = stocked(&world, &writer, &pool, 1).await?;
        let due = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
        ok(writer.apply(world.lapses(order(&orders, 0)?, due)?).await, "the order states when it lapses")?;
        ok(writer.apply(world.declares(world.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind")?;
        wait_for(&lane, &writer, 1).await?;
        let (ungranted, moved) = (refusals(&lane, &writer, Cause::Node(NodeRefusal::NotGranted)).await?, receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?);
        if ungranted != 1 || !moved.is_empty() {
            return Err(Failure::unequal("the recorded refusals of an agent with no grant, and the receipts of the order", "1 and none", &(ungranted, moved)));
        }
        // A stored firing, altered: each is refused and nothing is written.
        let (lane, _world, writer, orders, dues) = lapsing(1, 1).await?;
        wait_for(&lane, &writer, 1).await?;
        let record = Record::read(&lane.walls, &writer).await?;
        let held = record.acts().iter().flat_map(|act| act.stored()).find(|held| engine::command::Command::decode(held).is_ok_and(|command| command.initiated().is_some())).ok_or_else(|| Failure::missing("stored firing", "the record"))?;
        let initiated = engine::command::Command::decode(held)?.initiated().cloned().ok_or_else(|| Failure::missing("cause of a firing", "the stored command"))?;
        let due = dues.first().copied().ok_or_else(|| Failure::missing("due time", &dues))?;
        let swapped = |from: &[u8], to: &[u8]| -> Result<Vec<u8>, Failure> {
            let at = held.windows(from.len()).position(|window| window == from).ok_or_else(|| Failure::missing("field in the stored bytes", from))?;
            let end = at.checked_add(from.len()).ok_or_else(|| Failure::overflow("the end of the field"))?;
            let mut forged = held.to_vec();
            let _removed: Vec<u8> = forged.splice(at..end, to.iter().copied()).collect();
            Ok(forged)
        };
        let before = triggers(&lane.walls, &writer).await?.len();
        let forgeries = [
            (swapped(initiated.agent().as_bytes(), id::issue().as_bytes())?, TimedRefusal::CauseAgentNotAutomation),
            (swapped(&due.to_be_bytes(), &plus(due, 1)?.to_be_bytes())?, TimedRefusal::CauseNotNextDue),
            (swapped(order(&orders, 0)?.as_bytes(), initiated.agent().as_bytes())?, TimedRefusal::CauseUnitNotOfKind),
        ];
        for (forged, want) in forgeries {
            match writer.apply(engine::command::Command::decode(&forged)?).await {
                Err(Refusal::Timed(got)) if got == want => {}
                other => return Err(Failure::unrefused(&want, &other).within("a forged firing")),
            }
        }
        let after = triggers(&lane.walls, &writer).await?.len();
        if after != before {
            return Err(Failure::unequal("the triggers after refused forgeries", &before, &after));
        }
        let (_bare, bare_world, bare_writer) = crate::shared::founded_as(Clock::Hand, Automated::Absent).await?;
        match bare_writer.apply(bare_world.declares(bare_world.expiring("lapse", STAMP, 1)?).await?).await {
            Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == Cause::Kind(engine::kind_rules::refusal::Rule::Firing(TimedRefusal::NoAutomationAgent)) => Ok(()),
            other => Err(Failure::unrefused(&TimedRefusal::NoAutomationAgent, &other).within("a scheduled kind on a wall with no automation agent")),
        }
    })
}

#[test]
fn atomic_a_firing_whose_call_is_refused_leaves_the_others_and_the_orders_as_they_were() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = holding(2).await?;
        let base = now(&world, &writer, order(&orders, 0)?).await?;
        for at in 0..2 {
            ok(writer.apply(world.rated(order(&orders, at)?, 3)?).await, "states the worth of an order")?;
            ok(writer.apply(world.lapses(order(&orders, at)?, plus(base, SECOND)?)?).await, "an order states when it lapses")?;
        }
        ok(writer.apply(world.declares(world.expiring("too-large", STAMP, 1)?).await?).await, "declares the kind that states too much")?;
        ok(writer.apply(world.declares(world.expiring("good", STAMP, 1)?).await?).await, "declares the good kind")?;
        wait_for_commands(&lane, &writer, 4).await?;
        wait(SECOND).await?;
        let refused = headers(&lane.walls, &writer).await?.iter().filter(|header| matches!(header.outcome(), Written::Refused(_))).count();
        let (one, two) = (receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?, receipts(&lane.walls, &writer, &world, order(&orders, 1)?).await?);
        // The first refusal is an act of its own; the second of the same operation and cause is held by a repeat row (Decided 2026-11-14b).
        if refused >= 1 && one == [3] && two == [3] { Ok(()) } else { Err(Failure::unequal("the refused acts and the receipts of each order", "one or more, [3] and [3]", &(refused, one, two))) }
    })
}

#[test]
fn isolated_a_firing_in_one_wall_never_acts_in_another() -> Result<(), Failure> {
    run(async {
        let lane = crate::shared::lane().await?;
        let mut walls = Vec::new();
        for _each in 0_i32..2_i32 {
            let (world, writer) = crate::shared::founded_on(&lane, Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
            let pool = crate::shared::given_authority(&world, &writer).await?;
            let orders = stocked(&world, &writer, &pool, 1).await?;
            let due = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
            ok(writer.apply(world.lapses(order(&orders, 0)?, due)?).await, "the order states when it lapses")?;
            walls.push((world, writer, orders));
        }
        let [(a, writer_a, orders_a), (b, writer_b, orders_b)] = walls.as_slice() else { return Err(Failure::unequal("the walls founded", &2, &walls.len())) };
        // Only wall A declares the kind: its firing is its own and wall B, whose order is as due, is not touched.
        ok(writer_a.apply(a.declares(a.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind in wall A")?;
        wait_for(&lane, writer_a, 1).await?;
        wait(plus(SECOND, SECOND / 2)?).await?;
        let (in_a, in_b) = (fired(&lane.walls, writer_a).await?, fired(&lane.walls, writer_b).await?);
        let own_a = a.automation()?;
        let names_own = in_a.iter().all(|row| row.agent() == own_a);
        let moved_b = receipts(&lane.walls, writer_b, b, order(orders_b, 0)?).await?;
        let moved_a = receipts(&lane.walls, writer_a, a, order(orders_a, 0)?).await?;
        if in_a.len() == 1 && in_b.is_empty() && names_own && moved_b.is_empty() && moved_a == [1] { Ok(()) } else { Err(Failure::unequal("the firings and receipts of each wall", &(("one by", own_a, [1_i32]), "none in wall B"), &((in_a, moved_a), (in_b, moved_b)))) }
    })
}

#[test]
fn concurrent_callers_acting_on_the_due_orders_while_the_kind_fires_are_all_written() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders, _dues) = lapsing(8, 0).await?;
        let mut asks = Vec::new();
        for at in 0..8 {
            let (asking, command) = (writer.clone(), world.pays(order(&orders, at)?)?);
            asks.push(tokio::spawn(async move { asking.apply(command).await }));
        }
        for ask in asks {
            let _done = applied(ask.await?, "a concurrent payment")?;
        }
        wait_for(&lane, &writer, 8).await?;
        let mut held = Vec::new();
        for at in 0..8 {
            held.push(receipts(&lane.walls, &writer, &world, order(&orders, at)?).await?);
        }
        let versions: Vec<record::state::VersionRow<base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, store::record::state::VersionColumn::Table).await?;
        let mut contiguous = true;
        for each in &orders {
            let mut numbers: Vec<i64> = versions.iter().filter(|row| row.unit() == each.unit()).map(record::state::VersionRow::version).collect();
            numbers.sort_unstable();
            contiguous = contiguous && numbers.iter().zip(1_i64..).all(|(number, want)| *number == want);
        }
        let firings = fired(&lane.walls, &writer).await?.len();
        if firings == 8 && held.iter().all(|one| one == &[1]) && contiguous { Ok(()) } else { Err(Failure::unequal("the firings, the receipts of each order, and that the versions are contiguous", "8, [1] each, true", &(firings, held, contiguous))) }
    })
}

#[test]
fn audited_the_act_names_the_automation_agent_the_kind_the_due_time_and_the_unit_and_a_refused_one_shows_who_and_why() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders, dues) = lapsing(1, 1).await?;
        wait_for(&lane, &writer, 1).await?;
        let all = headers(&lane.walls, &writer).await?;
        let nodes: Vec<action::node::Row<Cause, base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let firings = fired(&lane.walls, &writer).await?;
        let [one] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let caused = one.caused_by().ok_or_else(|| Failure::missing("cause of the firing", &one.id()))?;
        let header = all.iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", "the wall's headers"))?;
        let node = nodes.iter().find(|node| node.transaction() == header.id()).ok_or_else(|| Failure::missing("act node of the firing", &header.id()))?;
        let due = dues.first().copied().ok_or_else(|| Failure::missing("due time", &dues))?;
        let names = one.agent() == world.automation()? && one.agent() != world.agent && caused.kind() == "lapse" && caused.version() == 1 && caused.by() == (By::TimeOn { due, node: order(&orders, 0)? }) && node.called() == Called::One(Operation::State);
        let (lane_b, world_b, writer_b, pool_b) = shop(Clock::Hand, Automated::Granting(Vec::new())).await?;
        let orders_b = stocked(&world_b, &writer_b, &pool_b, 1).await?;
        let due_b = plus(now(&world_b, &writer_b, order(&orders_b, 0)?).await?, SECOND)?;
        ok(writer_b.apply(world_b.lapses(order(&orders_b, 0)?, due_b)?).await, "the order states when it lapses")?;
        ok(writer_b.apply(world_b.declares(world_b.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind")?;
        wait_for(&lane_b, &writer_b, 1).await?;
        let firings_b = fired(&lane_b.walls, &writer_b).await?;
        let [refused] = firings_b.as_slice() else { return Err(Failure::unequal("the refused firings", "one", &firings_b)) };
        let header_b = headers(&lane_b.walls, &writer_b).await?.into_iter().find(|header| header.trigger() == refused.id()).ok_or_else(|| Failure::missing("transaction of the firing", "the wall's headers"))?;
        let shows = refused.agent() == world_b.automation()? && refused.caused_by().map(trigger::source::Caused::by) == Some(By::TimeOn { due: due_b, node: order(&orders_b, 0)? }) && header_b.outcome() == Written::Refused(Cause::Node(NodeRefusal::NotGranted));
        if names && shows { Ok(()) } else { Err(Failure::unequal("that the applied firing names agent, kind, due time, unit and operation, and that the refused one shows who and why", &(true, true), &(names, shows))) }
    })
}

#[test]
fn load_the_time_per_scheduled_act_is_printed_for_sixty_four_due_orders() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = holding(64).await?;
        let due = plus(now(&world, &writer, order(&orders, 0)?).await?, SECOND)?;
        for at in 0..64 {
            ok(writer.apply(world.lapses(order(&orders, at)?, due)?).await, "an order states when it lapses")?;
        }
        ok(writer.apply(world.declares(world.expiring("lapse", STAMP, 1)?).await?).await, "declares the kind")?;
        wait(SECOND).await?;
        let began = std::time::Instant::now();
        wait_for(&lane, &writer, 64).await?;
        let elapsed = began.elapsed();
        let firings = fired(&lane.walls, &writer).await?.len();
        support::say!("load: {firings} scheduled acts for 64 due orders written within {elapsed:?} of the due time (the writer looks every tenth of a second)");
        if firings == 64 { Ok(()) } else { Err(Failure::unequal("the firings", &64_i32, &firings)) }
    })
}

