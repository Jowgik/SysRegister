//! Correct (bar 5): each rule of a unit, with a good case beside its refusal, so a refusal cannot pass for the wrong reason.
//! Each refusal is asserted by its exact variant and code: a rule of a unit is recorded as a refused transaction with its
//! cause; a trigger not proven is `Unproven` and writes nothing; a failure of the engine is an `Err`.

use base::text;
use base::id as attribute;
use crate::common::{Failure, Mounting as _, World, applied, count, denied, lane, ok, one, outside_count, refused, run};
use base::fact::FactValue;
use record::fact::Stance;
use engine::command::{Changing, FactAsk};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::Clock;
use record::refusal::Refusal as RecordRefusal;
use engine::cause::Cause;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::key::KeyNamed;
use trigger::refusal::Refusal as TriggerRefusal;
use base::id;
use base::refusal::Refusal as UnitRefusal;

#[test]
fn correct_a_start_states_a_fact_and_a_value_only_where_its_unit_holds_one_and_a_unit_starts_once() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let unit = world.began(&writer, open.clone(), 0, "a start with a fact and a zero").await?;
        let no_fact = world.command("start", Vec::new())?.starting(world.valued_start(open.clone())?.stating(world.active()?));
        // The core sets no least count of facts (founder, 2026-11-12, on JG314: "retire? update."): a start with no fact
        // starts. A start missing a fact its declaration requires is JG314 (the next test).
        ok(writer.apply(no_fact).await, "a start with no fact")?;
        // Value is no required property of a unit (founder-rulings.md#atoms-and-units, 2026-11-12): a start with a fact and
        // no line starts.
        let no_value = world.command("start", Vec::new())?.starting(world.valued_start(open.clone())?.stating(world.active()?).stating(world.fact("a name")?));
        ok(writer.apply(no_value).await, "a start with a fact and no value")?;
        // The id of a started unit is the engine's: the only way to ask for it again is to send its start again, under a
        // transaction of its own.
        let again = world.valued_start(open.clone())?.stating(world.active()?).stating(world.fact("a name")?);
        ok(writer.apply(world.command("start", Vec::new())?.starting(again.clone())).await, "a start sent once")?;
        denied(
            writer.apply(world.command("start", Vec::new())?.starting(again)).await,
            &Cause::Record(RecordRefusal::UnitAlreadyStarted),
            "a unit started twice",
        )?;
        let first = world.valued_start(open.clone())?.stating(world.active()?).stating(world.fact("a")?);
        let both = world
            .command("start", Vec::new())?
            .starting(first.clone())
            .starting(first);
        denied(writer.apply(both).await, &Cause::Record(RecordRefusal::UnitAlreadyStarted), "a unit started twice in one command")?;
        let nothing = world.command("change", Vec::new())?.changing(Changing::new(unit));
        denied(writer.apply(world.delivered(nothing)?).await, &Cause::Node(node::refusal::Refusal::OperationNotOne), "a change that states nothing calls no operation (design.md 4.2)")?;
        Ok(())
    })
}

#[test]
fn correct_a_start_missing_a_fact_its_declaration_requires_is_refused_jg314_and_a_start_stating_it_starts() -> Result<(), Failure> {
    run(async {
        let required = attribute::issue();
        let mut world = World::mounting().describes(vec![(required, World::any_text().needing(base::fact::Need::Required))]);
        let (_lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let lacking = world.valued_start(open.clone())?.stating(world.active()?).stating(world.fact("a name")?);
        let refusal = refused(
            writer.apply(world.command("start", Vec::new())?.starting(lacking)).await,
            &Cause::Record(RecordRefusal::StartWithoutFact),
            "a start that states no fact the declaration requires",
        )?;
        if refusal.cause().code() != "JG314" {
            return Err(Failure::unequal("the refusal's code", "JG314", refusal.cause().code()));
        }
        let text = text::parse("a name")?;
        let stating = world.valued_start(open.clone())?.stating(world.active()?)
            .stating(world.fact("a name")?)
            .stating(FactAsk::new(required, FactValue::text(text)?, Stance::Assert));
        ok(writer.apply(world.command("start", Vec::new())?.starting(stating)).await, "a start that states the required fact")?;
        Ok(())
    })
}

#[test]
fn correct_a_holding_goes_below_zero_only_where_its_unit_may_owe_and_above_only_where_it_may_hold() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (_lane, writer) = one(&mut world).await?;
        let keeps = world.began(&writer, World::sides(false, true), 5, "a unit that may hold, 5").await?;
        let owes = world.began(&writer, World::sides(true, true), 0, "a unit that may owe and hold").await?;
        let only_owes = world.began(&writer, World::sides(true, false), 0, "a unit that may owe and not hold").await?;
        denied(writer.apply(world.change(keeps, -6)?).await, &Cause::Record(RecordRefusal::HoldingBelowZero), "below zero where it may not owe")?;
        ok(writer.apply(world.change(keeps, -5)?).await, "down to zero, the exact amount")?;
        ok(writer.apply(world.change(owes, -6)?).await, "below zero where it may owe")?;
        denied(writer.apply(world.change(only_owes, 1)?).await, &Cause::Record(RecordRefusal::HoldingAboveZero), "above zero where it may not hold")?;
        ok(writer.apply(world.change(only_owes, -1)?).await, "below zero where it may owe and not hold")?;
        Ok(())
    })
}

#[test]
fn correct_each_measure_of_a_transaction_balances_by_its_paths_and_every_unit_it_names_exists() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let shop = world.began(&writer, open.clone(), 0, "the shop").await?;
        let till = world.began(&writer, open, 0, "the till").await?;
        let balanced = vec![world.path(5, shop, till)?, world.path(-5, till, shop)?];
        ok(writer.apply(world.command("a sale", balanced)?).await, "paths that balance")?;
        let single = vec![world.path(5, shop, till)?];
        ok(writer.apply(world.command("a transfer", single)?).await, "a single path is a transfer (design.md, section 5)")?;
        let held: Vec<record::value::HoldingRow<base::mark::Read>> = crate::common::rows(&lane.walls, &writer, store::record::value::HoldingColumn::Table).await?;
        let balance_of = |unit: id::Uuid| held.iter().filter(|row| row.unit() == unit).map(record::value::HoldingRow::amount).sum::<i64>();
        if balance_of(shop) != -15 || balance_of(till) != 15 {
            return Err(Failure::unequal("the shop and the till after a sale of 10 and a transfer of 5", &(-15, 15), &(balance_of(shop), balance_of(till))));
        }
        let overflow = vec![world.path(i64::MAX, shop, till)?, world.path(i64::MAX, shop, till)?];
        denied(writer.apply(world.command("huge", overflow)?).await, &Cause::Record(record::refusal::Refusal::AmountOverflow), "paths past 64 bits")?;
        let to_nowhere = vec![world.path(5, shop, id::issue())?, world.path(-5, till, shop)?];
        denied(writer.apply(world.command("a sale", to_nowhere)?).await, &Cause::Transaction(TransactionRefusal::PathUnitUnknown), "a path to a unit with no start")?;
        Ok(())
    })
}

#[test]
fn correct_a_trigger_is_proven_by_its_origins_key_at_the_writers_time_or_nothing_is_written() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let reason = String::from("start");
        // The command states a start, so it is one proven act whose trigger names the operation's action; the proof is what these
        // cases test, and the judged act is a real one, not an empty call refused at signing.
        let starting = world.valued_starting(World::sides(true, true))?;
        let ask = |received| engine::command::Command::new(received, reason.clone(), Vec::new()).map(|command| command.starting(starting.clone()));
        let good = writer.apply(world.start(World::sides(true, true))?.0).await;
        ok(good, "a trigger signed by the origin's key")?;
        let held = (
            count(&lane.walls, &writer, store::trigger::Column::Table).await?,
            count(&lane.walls, &writer, store::transaction::Column::Table).await?,
        );
        let forged = ask(world.received_with(world.forged_key()?)?)?;
        match writer.apply(forged).await {
            Ok(Outcome::Unproven(TriggerRefusal::ProofDoesNotMatch)) => {}
            other => return Err(Failure::unrefused(&TriggerRefusal::ProofDoesNotMatch, &other).within("a proof made with another secret, unproven")),
        }
        let other_key = trigger::key::OriginKey::new(
            |named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => world.agent },
            &world.secret,
        )?;
        match writer.apply(ask(world.received_with(other_key)?)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyUnknown)) => {}
            other => return Err(Failure::unrefused(&TriggerRefusal::KeyUnknown, &other).within("a key the engine does not hold, unproven")),
        }
        let triggers = count(&lane.walls, &writer, store::trigger::Column::Table).await?;
        let headers = count(&lane.walls, &writer, store::transaction::Column::Table).await?;
        if (triggers, headers) != held {
            return Err(Failure::unequal("the triggers and transactions after the unproven triggers", &held, &(triggers, headers)));
        }
        Ok(())
    })
}

#[test]
fn correct_a_key_that_ended_before_the_writers_time_proves_nothing() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let lane = lane().await?;
        let writer = lane.found(&mut world, Clock::System).await?;
        world.wall = writer.wall();
        ok(writer.apply(world.command("ends the origin's key", Vec::new())?.ending_key(world.key)).await, "the act that ends the origin's key")?;
        match writer.apply(world.start(World::sides(true, true))?.0).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyEnded)) => Ok(()),
            other => Err(Failure::unrefused(&TriggerRefusal::KeyEnded, &other).within("a key that ended, unproven")),
        }
    })
}

#[test]
fn correct_a_key_changes_only_by_an_act_that_is_sealed_and_its_rule_refusals_are_recorded() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let second = trigger::key::OriginKey::new(
            |named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => world.agent },
            &world.secret,
        )?;
        let begins = |key| world.command("begins a key", Vec::new()).map(|command| command.beginning_key(key));
        let keys = count(&lane.walls, &writer, store::trigger::key::KeyColumn::Table).await?;
        let acts = count(&lane.walls, &writer, store::transaction::Column::Table).await?;
        ok(writer.apply(begins(second.public())?).await, "the act that begins a key")?;
        let left = (count(&lane.walls, &writer, store::trigger::key::KeyColumn::Table).await?, count(&lane.walls, &writer, store::transaction::Column::Table).await?);
        let wanted = (keys.checked_add(1).ok_or(Failure::overflow("a count of keys"))?, acts.checked_add(1).ok_or(Failure::overflow("a count of acts"))?);
        if left != wanted {
            return Err(Failure::unequal("the key rows and the transactions after an act that begins a key", &wanted, &left));
        }
        denied(writer.apply(begins(second.public())?).await, &Cause::Trigger(TriggerRefusal::KeyIdAmbiguous), "a key id the wall holds")?;
        let unknown = world.command("ends a key", Vec::new())?.ending_key(id::issue());
        denied(writer.apply(unknown).await, &Cause::Trigger(TriggerRefusal::KeyUnknown), "a key the wall does not hold")?;
        let ends = world.command("ends the first key", Vec::new())?.ending_key(world.key);
        ok(writer.apply(ends).await, "the act that ends the first key")?;
        let ends_again = world.command("ends it again", Vec::new())?.ending_key(world.key);
        match writer.apply(ends_again).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyEnded)) => Ok(()),
            other => Err(Failure::unrefused(&TriggerRefusal::KeyEnded, &other).within("an act signed by a key that ended, unproven")),
        }
    })
}

#[test]
fn correct_a_command_proven_for_another_wall_is_refused_at_this_wall() -> Result<(), Failure> {
    run(async {
        let (mut mine, other) = (World::mounting(), World::mounting());
        let lane = lane().await?;
        let writer = lane.found(&mut mine, Clock::System).await?;
        // The other company's key is a key of this wall too: its claim is proven, and names another wall. Its agent is started under
        // this wall's Agent kind first, since a key names an agent the wall started (JG438).
        let arrived = engine::command::Starting::of_version_as(&mine.agent_kind()?, other.agent)?.stating(mine.active()?).stating(mine.fact("a name")?);
        ok(writer.apply(mine.starts(&arrived)?).await, "the other company's agent started under this wall's Agent kind")?;
        ok(writer.apply(mine.command("begins the other company's key", Vec::new())?.beginning_key(other.origin_key()?.public())).await, "the act that begins the other company's key")?;
        mine.wall = writer.wall();
        mine.boot(&writer).await?;
        ok(writer.apply(mine.start(World::sides(true, true))?.0).await, "a command of this wall")?;
        let before = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        match writer.apply(other.start(World::sides(true, true))?.0).await {
            Ok(Outcome::Unproven(TriggerRefusal::ClaimOfAnotherWall)) => {}
            got => return Err(Failure::unrefused(&TriggerRefusal::ClaimOfAnotherWall, &got).within("another company's command, unproven")),
        }
        let units = count(&lane.walls, &writer, store::record::start::StartColumn::Table).await?;
        if units == before { Ok(()) } else { Err(Failure::unequal("the units after a refused wall", &before, &units)) }
    })
}

#[test]
fn correct_one_writer_serves_a_wall_and_a_wall_without_one_has_none() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (walls, url, keys) = crate::common::fresh(16).await?;
        let walls = std::sync::Arc::new(walls);
        let first = <World as crate::common::Walled>::found_on(&walls, &mut world, Clock::System).await?;
        // The wall is reopened from a recorded transaction of it: its first command.
        world.boot(&first).await?;
        let recorded = crate::common::recorded(&walls, &first).await?;
        // A wall never opened by an engine: a second engine over the same database, which has opened none.
        let second = engine::walls::Walls::connect(&url, 2, keys, crate::common::unsigned()).await?;
        match second.writer(&recorded).await {
            Err(Refusal::WallNotOpen) => {}
            other => return Err(Failure::unrefused(&Refusal::WallNotOpen, &other).within("a wall never opened")),
        }
        match walls.open(&recorded, Clock::System).await {
            Err(Refusal::WallAlreadyOpen) => {}
            other => return Err(Failure::unrefused(&Refusal::WallAlreadyOpen, &other).within("a second writer for a wall")),
        }
        let again = walls.writer(&recorded).await?;
        if first.wall() == world.wall && again.wall() == world.wall { Ok(()) } else { Err(Failure::unequal("the wall each writer serves", &world.wall, &(first.wall(), again.wall()))) }
    })
}

#[test]
fn correct_the_writers_time_never_goes_back_and_a_replay_with_no_time_left_is_refused() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let open = World::sides(true, true);
        // The times come from an earlier record, as the engine answered it (option D: no caller states a time): five
        // commands (the founding act among them) on the system clock, replayed with the last two in swapped order, so the last time goes back.
        let recorded = lane().await?;
        let system = recorded.found(&mut world, Clock::System).await?;
        let mut answered = vec![world.founded()?, system.apply(world.bootstrap()?).await?];
        for moving in world.moves_to_valued_kinds().await? {
            answered.push(system.apply(moving).await?);
        }
        for _command in 0_i32..3_i32 {
            answered.push(system.apply(world.start(open.clone())?.0).await?);
        }
        // The founding act's time, the first command's and the moves the boot makes: the times of everything before the first start.
        let founding_and_first: Vec<Outcome> = answered.iter().take(world.moves_to_valued_kinds().await?.len().checked_add(2).ok_or(Failure::overflow("a count of answers"))?).cloned().collect();
        // The last two of the answers swapped, wherever the boot's own commands put them.
        let last = answered.len().checked_sub(1).ok_or_else(|| Failure::missing("answer to swap", &answered))?;
        answered.swap(last.checked_sub(1).ok_or_else(|| Failure::missing("second answer to swap the last with", &last))?, last);
        let lane = recorded.sharing().await?;
        let by = crate::common::recorded(&recorded.walls, &system).await?;
        let writer = lane.refound(&world, &by, Clock::Replay(answered)).await?;
        world.boot(&writer).await?;
        let first = applied(writer.apply(world.start(open.clone())?.0).await, "time 10")?;
        let second = applied(writer.apply(world.start(open.clone())?.0).await, "time 20")?;
        if first.time() >= second.time() {
            return Err(Failure::unequal("the time of a later command, after the first's", &first.time(), &second.time()));
        }
        let back = refused(writer.apply(world.start(open.clone())?.0).await, &Cause::Unit(UnitRefusal::ClockWentBack), "time 15 after 20")?;
        // The refusal is a recorded transaction (bar 10): it is dated at the wall's last time, never before it.
        if back.time() != second.time() {
            return Err(Failure::unequal("the date of the refusal of time 15, the wall's last time", &second.time(), &back.time()));
        }
        // Its reading is spent with it: the replay holds no time for a further command.
        match writer.apply(world.start(open.clone())?.0).await {
            Err(Refusal::ReplayExhausted) => {}
            other => return Err(Failure::unrefused(&Refusal::ReplayExhausted, &other).within("after the recorded refusal of time 15")),
        }
        // Beside it: a replay that holds the times of the founding act, the first command and the boot's moves only has no time left for the next command.
        let spent = recorded.sharing().await?;
        let last = spent.refound(&world, &by, Clock::Replay(founding_and_first)).await?;
        world.boot(&last).await?;
        match last.apply(world.start(open.clone())?.0).await {
            Err(Refusal::ReplayExhausted) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::ReplayExhausted, &other).within("a replay with no time left")),
        }
    })
}

#[test]
fn correct_a_founding_act_that_is_not_proven_keeps_no_key_and_a_proven_one_keeps_its_key() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let mut world = World::mounting();
        // The project is a wall of its own on a database of its own, so that the counts of this lane's rows are the wall's alone.
        let project_lane = crate::common::lane().await?;
        fixture::mounted::mount(&project_lane.walls, &mut world).await?;
        let foundation = lane.walls.foundation(Clock::System).await?;
        world.wall = foundation.wall();
        world.first_agent_of()?;
        let other = trigger::key::OriginKey::new(
            |named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => world.agent },
            &world.secret,
        )?;
        match Box::pin(lane.walls.found(foundation, other.public(), world.founding()?)).await {
            Err(Refusal::FoundingNotApplied(_)) => {}
            other => return Err(Failure::unequal("a founding signed by a key the wall was not given", "FoundingNotApplied", &other.map(|(_writer, outcome)| outcome))),
        }
        let kept = outside_count(&lane.url, store::trigger::key::KeyColumn::Table).await?;
        if kept != 0 {
            return Err(Failure::unequal("the key rows a refused founding left", &0, &kept));
        }
        let mut good = World::mounting();
        let writer = lane.found(&mut good, Clock::System).await?;
        let kept = count(&lane.walls, &writer, store::trigger::key::KeyColumn::Table).await?;
        if kept != 1 {
            return Err(Failure::unequal("the key rows an applied founding keeps", &1, &kept));
        }
        Ok(())
    })
}

#[test]
fn correct_every_refusal_of_the_engine_has_its_own_code_and_a_passed_up_one_shows_its_own() -> Result<(), Failure> {
    let state = Refusal::state("23505")?;
    let own = [
        Refusal::ConfigurationInvalid,
        Refusal::ArgumentInvalid,
        Refusal::UniqueViolation(state.clone()),
        Refusal::ForeignKeyViolation(state.clone()),
        Refusal::NotNullViolation(state.clone()),
        Refusal::CheckViolation(state.clone()),
        Refusal::DatabaseOther(state),
        Refusal::DatabaseNoState,
        Refusal::SqlStateMalformed,
        Refusal::Io,
        Refusal::Tls,
        Refusal::Protocol,
        Refusal::RowNotFound,
        Refusal::TypeNotFound,
        Refusal::ColumnIndexOutOfBounds,
        Refusal::ColumnNotFound,
        Refusal::ColumnDecode,
        Refusal::Encode,
        Refusal::Decode,
        Refusal::AnyDriver,
        Refusal::PoolTimedOut,
        Refusal::PoolClosed,
        Refusal::WorkerCrashed,
        Refusal::MigrationMismatch(1),
        Refusal::MigrationSource,
        Refusal::MigrationMissing(1),
        Refusal::MigrationNotPresent(1),
        Refusal::of_migrate(&sqlx::migrate::MigrateError::VersionTooOld(1, 2)),
        Refusal::of_migrate(&sqlx::migrate::MigrateError::VersionTooNew(3, 1)),
        Refusal::MigrationDirty(1),
        Refusal::MigrationForceNotSupported,
        Refusal::MigrationUnlisted,
        Refusal::BeginFailed,
        Refusal::SavePointInvalid,
        Refusal::SqlxUnlisted,
        Refusal::ValueNotBound,
        Refusal::ValueOutOfRange,
        Refusal::WriterClosed,
        Refusal::AnswerLost,
        Refusal::ReplayExhausted,
        Refusal::FoundingNotApplied(engine::refusal::Unfounded::Unproven(TriggerRefusal::KeyEnded)),
        Refusal::WallAlreadyOpen,
        Refusal::WallNotOpen,
        Refusal::StatementTooWide,
    ];
    let mut codes: Vec<&str> = own.iter().map(Refusal::code).collect();
    let held = codes.len();
    if codes.iter().any(|code| !code.starts_with("JG6")) {
        return Err(Failure::unequal("the codes of the engine's refusals", "each from JG600 to JG699", &codes));
    }
    codes.sort_unstable();
    codes.dedup();
    if codes.len() != held {
        return Err(Failure::unequal("the count of codes, one a refusal", &held, &codes.len()));
    }
    let passed = [
        (Refusal::from(UnitRefusal::IdNotVersion7), UnitRefusal::IdNotVersion7.code()),
        (Refusal::from(TriggerRefusal::KeyEnded), TriggerRefusal::KeyEnded.code()),
        (Refusal::from(TransactionRefusal::PathUnitUnknown), TransactionRefusal::PathUnitUnknown.code()),
        (Refusal::from(RecordRefusal::HoldingBelowZero), RecordRefusal::HoldingBelowZero.code()),
    ];
    for (refusal, code) in passed {
        if refusal.code() != code {
            return Err(Failure::unequal("the code a passed-up refusal shows", code, refusal.code()).within(&refusal));
        }
    }
    Ok(())
}
