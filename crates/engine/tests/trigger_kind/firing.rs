//! The bars of a reacting firing (core-rules.md), one check each, named by its bar. Mutant is out ("keep mutation nd privacy. run
//! the 13": the mutation and privacy runs are the founder's) and compatibility is N/A before a first release.
//!
//! The scene: a wall is founded with its first agent and its automation agent, the automation agent granted the operation State by
//! the founding act; the first agent starts orders, joins them to its pool and gives the automation agent authority over the pool (the
//! individual wall); the wall moves to the order kind and to an operation kind that states a number; a reacting kind that follows
//! orders is declared. When the first agent pays an order, the wall's automation agent acts a firing that states the receipt number on
//! that order.

use support::CausedBy as _;
use support::StartedBy as _;
use crate::shared::{fired, headers, ok, applied, receipts, run, shared_orders, shop, stocked, triggers, Automated, Lane, World, STAMP};
use action::operation::{Called, Operation};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::Starting;
use engine::recorded::Record;
use engine::refusal::Refusal;
use engine::sealing::{BlockRow, Sealed};
use engine::timed::refusal::Refusal as TimedRefusal;
use engine::writer::{Clock, Writer};
use node::refusal::Refusal as NodeRefusal;
use support::failure::Failure;
use trigger::source::By;
use transaction::outcome::Outcome as Written;
pub(crate) use fixture::shared::{order};

/// A wall that grants its automation agent State, holds `count` orders, and follows orders by the kind "receipt", which states 1.
async fn following(count: usize) -> Result<(Lane, World, Writer, Vec<Starting>), Failure> {
    let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
    let orders = stocked(&world, &writer, &pool, count).await?;
    ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the reacting kind")?;
    Ok((lane, world, writer, orders))
}

#[test]
fn immutable_a_new_kind_version_leaves_the_firing_the_one_before_it_acted_as_it_was() -> Result<(), Failure> {
    run(async {
        // The second order is worth 2 before the kind is declared, so its firing states 2 where the first order's states 1.
        let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
        let orders = stocked(&world, &writer, &pool, 2).await?;
        ok(writer.apply(world.rated(order(&orders, 1)?, 2)?).await, "states the worth of the second order")?;
        ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the reacting kind")?;
        let _first = applied(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the first order")?;
        let before: Vec<String> = triggers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        let heads: Vec<String> = headers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares version 2")?;
        let _second = applied(writer.apply(world.pays(order(&orders, 1)?)?).await, "pays the second order")?;
        let after: Vec<String> = triggers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        let after_heads: Vec<String> = headers(&lane.walls, &writer).await?.iter().map(|row| format!("{row:?}")).collect();
        let versions: Vec<i64> = fired(&lane.walls, &writer).await?.iter().filter_map(|row| row.caused_by().map(trigger::source::Caused::version)).collect();
        let (one, two) = (receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?, receipts(&lane.walls, &writer, &world, order(&orders, 1)?).await?);
        if before.iter().all(|row| after.contains(row)) && heads.iter().all(|row| after_heads.contains(row)) && versions == [1, 2] && one == [1] && two == [2] {
            Ok(())
        } else {
            Err(Failure::unequal("the versions that fired, the receipts of each order and the rows of the first firing", "[1, 2], [1], [2], every row as it was", &((versions, one, two), (before, after), (heads, after_heads))))
        }
    })
}

#[test]
fn deterministic_the_record_replays_to_the_same_rows_the_firings_included() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(2).await?;
        for at in 0..2 {
            ok(writer.apply(world.pays(order(&orders, at)?)?).await, "pays an order")?;
        }
        let record = Record::read(&lane.walls, &writer).await?;
        let fired_commands = record.acts().iter().flat_map(|act| act.stored()).filter(|held| engine::command::Command::decode(held).is_ok_and(|command| command.initiated().is_some())).count();
        if fired_commands != 2 {
            return Err(Failure::unequal("the firings the record holds", &2, &fired_commands));
        }
        let other = lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::standing("difference of the replay from the record", &found)) }
    })
}

#[test]
fn ssot_the_automation_agent_is_read_from_the_founding_act_by_a_writer_started_again_and_a_cause_is_held_once() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders, again) = shared_orders(2).await?;
        ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the reacting kind")?;
        let header = headers(&lane.walls, &writer).await?.into_iter().next().ok_or_else(|| Failure::missing("transaction", "the wall"))?;
        let _closed = writer.close().await?;
        let walls = again.walls(&lane).await?;
        let restarted = walls.open(&header, Clock::Hand).await?;
        ok(restarted.apply(world.pays(order(&orders, 0)?)?).await, "pays an order after the restart")?;
        let firings = fired(&walls, &restarted).await?;
        let facts: Vec<trigger::fact::Row<'_, base::mark::Read>> = crate::shared::rows(&walls, &restarted, store::trigger::fact::Column::Table).await?;
        let agents: Vec<Uuid> = firings.iter().map(trigger::Trigger::agent).collect();
        if agents == [world.automation()?] && facts.is_empty() { Ok(()) } else { Err(Failure::unequal("the agents of the firings and the count of trigger facts", &([world.automation()?], 0_i32), &(agents, facts.len()))) }
    })
}

#[test]
fn connected_the_fired_act_traces_to_the_act_that_caused_it_and_has_its_trigger_its_transaction_and_its_act_node() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(1).await?;
        let cause = applied(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order")?;
        let all = headers(&lane.walls, &writer).await?;
        let nodes: Vec<action::node::Row<Cause, base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let firings = fired(&lane.walls, &writer).await?;
        let [one] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let header = all.iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", &one.id()))?;
        let node = nodes.iter().any(|node| node.transaction() == header.id());
        let by_cause = one.caused_by().map(trigger::source::Caused::by) == Some(By::ActOn { act: cause.transaction(), unit: order(&orders, 0)? }) && all.iter().any(|held| held.id() == cause.transaction());
        if node && by_cause { Ok(()) } else { Err(Failure::unequal("that the firing has its act node, and that its cause is named and held", &(true, true), &(node, by_cause))) }
    })
}

#[test]
fn correct_a_firing_states_the_number_on_each_order_that_changed_and_on_no_other_and_a_kind_acts_only_after_it_is_declared() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
        let orders = stocked(&world, &writer, &pool, 4).await?;
        // An act before the kind is declared causes nothing.
        ok(writer.apply(world.pays(order(&orders, 3)?)?).await, "pays an order before the kind")?;
        // Two orders are worth 7 before the kind is declared: a firing states the unit's own fact.
        for at in 0..2 {
            ok(writer.apply(world.rated(order(&orders, at)?, 7)?).await, "states the worth of an order")?;
        }
        ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the kind")?;
        let early = fired(&lane.walls, &writer).await?;
        if !early.is_empty() {
            return Err(Failure::standing("firing caused by an act before the kind was declared", &early));
        }
        // One act that changes two orders is one firing for each, each naming its own unit; a third order that did not change is not touched.
        let both = world.pays(order(&orders, 0)?)?.changing(engine::command::Changing::new(order(&orders, 1)?).stating(engine::command::FactAsk::new(world.attribute, base::fact::FactValue::text("paid")?, record::fact::Stance::Assert)));
        ok(writer.apply(both).await, "pays two orders in one act")?;
        let mut held = Vec::new();
        for at in 0..4 {
            held.push(receipts(&lane.walls, &writer, &world, order(&orders, at)?).await?);
        }
        let firings = fired(&lane.walls, &writer).await?;
        let mut named: Vec<Uuid> = firings.iter().filter_map(|row| row.caused_by().and_then(|caused| match caused.by() { By::ActOn { act: _act, unit } => Some(unit), By::Act(_) | By::Time(_) | By::TimeOn { .. } => None })).collect();
        named.sort_unstable();
        let mut changed = vec![order(&orders, 0)?, order(&orders, 1)?];
        changed.sort_unstable();
        if held != [vec![7], vec![7], vec![], vec![]] || firings.len() != 2 || named != changed {
            return Err(Failure::unequal("the receipts of the orders, the firings and the units they name", &("[[7], [7], [], []]", 2, changed), &(held, firings.len(), named)));
        }
        // A wall whose founding started no automation agent refuses a reacting kind where it is declared.
        let (_bare, bare_world, bare_writer) = crate::shared::founded_as(Clock::Hand, Automated::Absent).await?;
        match bare_writer.apply(bare_world.declares(bare_world.reacting("receipt", STAMP, 1)?).await?).await {
            Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == Cause::Kind(engine::kind_rules::refusal::Rule::Firing(TimedRefusal::NoAutomationAgent)) => Ok(()),
            other => Err(Failure::unrefused(&TimedRefusal::NoAutomationAgent, &other).within("a reacting kind on a wall with no automation agent")),
        }
    })
}

/// How many headers of the wall are refused by `cause`.
async fn refusals(lane: &Lane, writer: &Writer, cause: Cause) -> Result<usize, Failure> {
    Ok(headers(&lane.walls, writer).await?.iter().filter(|header| header.outcome() == Written::Refused(cause.clone())).count())
}

#[test]
fn enforced_a_firing_whose_agent_lacks_the_grant_is_refused_and_recorded_and_a_forged_cause_is_refused() -> Result<(), Failure> {
    run(async {
        // The founding states no grant for the automation agent: the firing is a recorded refusal and the order does not move.
        let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(Vec::new())).await?;
        let orders = stocked(&world, &writer, &pool, 1).await?;
        ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the kind")?;
        let cause = applied(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order: the cause applies")?;
        let refused = refusals(&lane, &writer, Cause::Node(NodeRefusal::NotGranted)).await?;
        let moved = receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?;
        if refused != 1 || !moved.is_empty() || cause.versions().is_empty() {
            return Err(Failure::unequal("the firings refused by NotGranted, the receipts of the order and the versions its cause made", "1, none, one or more", &(refused, moved, cause.versions())));
        }
        // A stored firing of a wall that grants, as it stands and altered: each is refused and nothing is written.
        let (lane, world, writer, orders) = following(1).await?;
        ok(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order")?;
        let record = Record::read(&lane.walls, &writer).await?;
        let held = record.acts().iter().flat_map(|act| act.stored()).find(|held| engine::command::Command::decode(held).is_ok_and(|command| command.initiated().is_some())).ok_or_else(|| Failure::missing("stored firing", "the record"))?;
        let initiated = engine::command::Command::decode(held)?.initiated().cloned().ok_or_else(|| Failure::missing("cause of a firing", "the stored command"))?;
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
            (swapped(b"receipt", b"receipx")?, TimedRefusal::CauseKindNotInForce),
        ];
        for (forged, want) in forgeries {
            match writer.apply(engine::command::Command::decode(&forged)?).await {
                Err(Refusal::Timed(got)) if got == want => {}
                other => return Err(Failure::unrefused(&want, &other).within("a forged firing")),
            }
        }
        let after = triggers(&lane.walls, &writer).await?.len();
        if after == before { Ok(()) } else { Err(Failure::unequal("the triggers after refused forgeries", &before, &after)) }
    })
}

#[test]
fn enforced_a_command_a_kind_started_has_no_signature_to_give_and_is_refused_not_signed_jg423() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(1).await?;
        ok(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order")?;
        // The stored firing is a command the reacting kind started: it holds no key's proof, so asking it for its signature is
        // refused NotSigned (JG423, the trigger unit's own refusal), never answered with a signature.
        let record = Record::read(&lane.walls, &writer).await?;
        let held = record.acts().iter().flat_map(|act| act.stored()).find(|held| engine::command::Command::decode(held).is_ok_and(|command| command.initiated().is_some())).ok_or_else(|| Failure::missing("stored firing", "the record"))?;
        let command = engine::command::Command::decode(held)?;
        match command.signed() {
            Err(trigger::refusal::Refusal::NotSigned) => Ok(()),
            other => Err(Failure::unrefused(&trigger::refusal::Refusal::NotSigned, &other).within("a command a kind started")),
        }
    })
}

#[test]
fn atomic_a_firing_whose_call_is_refused_writes_nothing_or_a_refusal_and_does_not_undo_its_cause() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, pool) = shop(Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
        let orders = stocked(&world, &writer, &pool, 1).await?;
        // The order is worth 3 before any kind is declared: a firing states the unit's own fact.
        ok(writer.apply(world.rated(order(&orders, 0)?, 3)?).await, "states the worth of the order")?;
        // One kind states a number a second time (a recorded refusal); a kind that calls an operation the wall does not hold is refused
        // where it is declared (JG1415), so no firing of it is ever made; one is good.
        ok(writer.apply(world.declares(world.reacting("too-large", STAMP, 1)?).await?).await, "declares the kind that states too much")?;
        match writer.apply(world.declares(world.reacting("unheld", "nothing", 1)?).await?).await {
            Ok(engine::outcome::Outcome::Refused(done)) if done.cause() == Cause::Kind(engine::kind_rules::refusal::Rule::Firing(TimedRefusal::CallOperationNotHeld)) => {}
            other => return Err(Failure::unrefused(&TimedRefusal::CallOperationNotHeld, &other).within("the declaration of a kind that calls an operation not held")),
        }
        ok(writer.apply(world.declares(world.reacting("good", STAMP, 1)?).await?).await, "declares the good kind")?;
        let cause = applied(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order: the cause stays applied")?;
        let all = headers(&lane.walls, &writer).await?;
        let kept = all.iter().any(|header| header.id() == cause.transaction() && header.outcome() == Written::Applied);
        let refused = all.iter().filter(|header| matches!(header.outcome(), Written::Refused(_))).count();
        let by_kind: Vec<String> = fired(&lane.walls, &writer).await?.iter().filter_map(|row| row.caused_by().map(|caused| caused.kind().to_owned())).collect();
        let held = receipts(&lane.walls, &writer, &world, order(&orders, 0)?).await?;
        // Two refused acts: the declaration of the kind whose operation is not held (recorded at its declaration, JG1415) and the firing
        // of the kind that states a number a second time.
        if kept && refused == 2 && by_kind.len() == 2 && !by_kind.iter().any(|kind| kind == "unheld") && held == [3] {
            Ok(())
        } else {
            Err(Failure::unequal("that the cause is kept, the refused acts, the kinds that fired and the receipts", &(true, 2_i32, "the two kinds that are held", [3_i32]), &(kept, refused, by_kind, held)))
        }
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
            ok(writer.apply(world.declares(world.reacting("receipt", STAMP, 1)?).await?).await, "declares the kind")?;
            walls.push((world, writer, orders));
        }
        let [(a, writer_a, orders_a), (b, writer_b, orders_b)] = walls.as_slice() else { return Err(Failure::unequal("the walls founded", &2, &walls.len())) };
        ok(writer_a.apply(a.pays(order(orders_a, 0)?)?).await, "pays an order in wall A")?;
        let (fired_b, receipts_b) = (fired(&lane.walls, writer_b).await?, receipts(&lane.walls, writer_b, b, order(orders_b, 0)?).await?);
        if !fired_b.is_empty() || !receipts_b.is_empty() {
            return Err(Failure::unequal("the firings and receipts of wall B after an act in wall A", "none", &(fired_b, receipts_b)));
        }
        ok(writer_b.apply(b.pays(order(orders_b, 0)?)?).await, "pays an order in wall B")?;
        let (in_a, in_b) = (fired(&lane.walls, writer_a).await?, fired(&lane.walls, writer_b).await?);
        let (own_a, own_b) = (a.automation()?, b.automation()?);
        let names_own = in_a.iter().all(|row| row.agent() == own_a) && in_b.iter().all(|row| row.agent() == own_b);
        if in_a.len() == 1 && in_b.len() == 1 && names_own && own_a != own_b { Ok(()) } else { Err(Failure::unequal("the firings of each wall, one each by its own wall's agent", &(own_a, own_b), &(in_a, in_b))) }
    })
}

#[test]
fn concurrent_callers_paying_orders_at_once_each_cause_one_firing_and_every_act_is_written() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(8).await?;
        let mut asks = Vec::new();
        for at in 0..8 {
            let (asking, command) = (writer.clone(), world.pays(order(&orders, at)?)?);
            asks.push(tokio::spawn(async move { asking.apply(command).await }));
        }
        for ask in asks {
            let _done = applied(ask.await?, "a concurrent payment")?;
        }
        let mut held = Vec::new();
        for at in 0..8 {
            held.push(receipts(&lane.walls, &writer, &world, order(&orders, at)?).await?);
        }
        let firings = fired(&lane.walls, &writer).await?.len();
        if firings == 8 && held.iter().all(|one| one == &[1]) { Ok(()) } else { Err(Failure::unequal("the firings, and the receipts of each order", "8, [1] each", &(firings, held))) }
    })
}

#[test]
fn audited_the_act_names_the_automation_agent_and_what_caused_it_and_a_refused_one_shows_who_and_why() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(1).await?;
        let cause = applied(writer.apply(world.pays(order(&orders, 0)?)?).await, "pays the order")?;
        let all = headers(&lane.walls, &writer).await?;
        let nodes: Vec<action::node::Row<Cause, base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        let firings = fired(&lane.walls, &writer).await?;
        let [one] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let caused = one.caused_by().ok_or_else(|| Failure::missing("cause of the firing", &one.id()))?;
        let header = all.iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", "the wall's headers"))?;
        let node = nodes.iter().find(|node| node.transaction() == header.id()).ok_or_else(|| Failure::missing("act node of the firing", &header.id()))?;
        let names = one.agent() == world.automation()? && one.agent() != world.agent && caused.kind() == "receipt" && caused.version() == 1 && caused.by() == By::ActOn { act: cause.transaction(), unit: order(&orders, 0)? } && node.called() == Called::One(Operation::State);
        // The same for a firing that is refused: it shows who acted and why.
        let (lane_b, world_b, writer_b, pool_b) = shop(Clock::Hand, Automated::Granting(Vec::new())).await?;
        let orders_b = stocked(&world_b, &writer_b, &pool_b, 1).await?;
        ok(writer_b.apply(world_b.declares(world_b.reacting("receipt", STAMP, 1)?).await?).await, "declares the kind")?;
        let cause_b = applied(writer_b.apply(world_b.pays(order(&orders_b, 0)?)?).await, "pays the order")?;
        let firings_b = fired(&lane_b.walls, &writer_b).await?;
        let [refused] = firings_b.as_slice() else { return Err(Failure::unequal("the refused firings", "one", &firings_b)) };
        let header_b = headers(&lane_b.walls, &writer_b).await?.into_iter().find(|header| header.trigger() == refused.id()).ok_or_else(|| Failure::missing("transaction of the firing", "the wall's headers"))?;
        let shows = refused.agent() == world_b.automation()? && refused.caused_by().map(trigger::source::Caused::by) == Some(By::ActOn { act: cause_b.transaction(), unit: order(&orders_b, 0)? }) && header_b.outcome() == Written::Refused(Cause::Node(NodeRefusal::NotGranted));
        if names && shows { Ok(()) } else { Err(Failure::unequal("that the applied firing names agent, cause and operation, and that the refused one shows who and why", &(true, true), &(names, shows))) }
    })
}

#[test]
fn compile_proof_each_program_of_the_firing_is_compiled_alone_and_draws_what_it_names() -> Result<(), Failure> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let programs = manifest.join("tests").join("trigger_kind").join("programs");
    let out = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("firing-programs");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&programs)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found.sort();
    let mut wrong = Vec::new();
    for program in &found {
        match compile_proof::alone::check(program, &["engine", "unit", "base", "trigger", "action", "record"], &out) {
            Ok(said) => support::say!("held   {said}"),
            Err(said) => {
                support::say!("BROKEN {said}");
                wrong.push(said);
            }
        }
    }
    support::say!("compile proof of the firing: {} programs", found.len());
    if found.is_empty() { Err(Failure::missing("program", &programs)) } else if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("program that does not draw what it names", &wrong)) }
}

#[test]
fn load_the_time_per_fired_act_is_printed_for_sixty_four_orders() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, orders) = following(64).await?;
        let began = std::time::Instant::now();
        for at in 0..64 {
            ok(writer.apply(world.pays(order(&orders, at)?)?).await, "pays an order")?;
        }
        let elapsed = began.elapsed();
        let per = elapsed.as_micros().checked_div(64).ok_or_else(|| Failure::overflow("the microseconds of a payment"))?;
        let firings = fired(&lane.walls, &writer).await?.len();
        support::say!("load: 64 payments and {firings} fired acts in {elapsed:?}, {per} microseconds per payment with its firing");
        let blocks: Vec<BlockRow<base::mark::Read>> = crate::shared::rows(&lane.walls, &writer, engine::sealing::BlockColumn::Table).await?;
        if firings == 64 && blocks.iter().filter(|block| matches!(block.sealed(), Sealed::Act(_))).count() >= 128 { Ok(()) } else { Err(Failure::unequal("the firings and the sealed blocks", "64, and 128 sealed acts or more", &(firings, blocks.len()))) }
    })
}
