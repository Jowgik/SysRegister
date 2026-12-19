//! A command names the unit versions it read (`Command::reading`); the writer refuses it, writing nothing but its refusal, when a
//! unit is no longer at the version read (`ReadRefusal::Moved`, JG1390).

use unit::records::Stateful;
use crate::common::{StaleWorld, self, Founded, World, applied, found, lane, ok, refused, denied, rows, run, shown};
use base::fact::FactValue;
use base::id::Uuid;
use base::text;
use engine::command::{Declare, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::writer::Clock;
use record::fact::Stance;
use unit::records::{Entity, Sensitivity};
use unit::shelf::Shelf;
use action::operation::Operation;
use base::id;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, refusal::ReadRefusal};
use engine::outcome::Outcome;
use record::state::VersionRow;
pub(crate) use fixture::carry::carry;

const ALL: [Operation; 4] = [Operation::Start, Operation::State, Operation::Declare, Operation::BeginKey];

fn moved() -> Cause {
    Cause::Read(ReadRefusal::Moved)
}

/// The attribute the stand-in kind states its state by.
const RECORD_STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01);

/// The name of the kind of every unit these tests start: it describes the world's one attribute and starts in the state "open".
const RECORD: &str = "Record";

/// The kind body of `RECORD`: it states its state by `RECORD_STATE` and describes the world's one attribute.
fn record_body(world: &World) -> Result<Entity, String> {
    Entity::new(RECORD_STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(world.attribute, Sensitivity::NotSensitive)).map_err(shown)
}

/// A start of a unit of the kind `RECORD`, a kind version the wall holds: its sides are the kind's, in its first state.
fn record_start(world: &World) -> Result<Starting, String> {
    let open = FactValue::text(text::parse("open").map_err(shown)?).map_err(shown)?;
    let kind = Shelf::<Entity>::of(base::id::Uuid::nil()).declared(RECORD, record_body(world)?).map_err(shown)?.1;
    Ok(Starting::of_version(&kind).map_err(shown)?.stating(FactAsk::new(RECORD_STATE, open, Stance::Assert)).stating(world.fact("a name")?))
}

/// A command that starts `starting`.
fn starts(world: &World, starting: &Starting) -> Result<Command, String> {
    Ok(world.command("start", Vec::new())?.starting(starting.clone()))
}

/// A wall that holds the kind `RECORD` and its attributes declared, and one unit started: the unit's first version, as the outcome gave it.
async fn with_unit() -> Result<(common::Lane, Founded, Starting, VersionRow<Read>), String> {
    let lane = lane().await?;
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let wall = crate::scope::found_lane(&lane, &defines, World::new(), &ALL, Vec::new()).await?;
    let state = FactDeclaration::parse(&RECORD_STATE.to_string(), &World::any_text()).map_err(shown)?;
    let taken = FactDeclaration::parse(&wall.world.attribute.to_string(), &World::any_text()).map_err(shown)?;
    let covers = [taken.clone(), state.clone()];
    ok(pwriter.apply(project.declaring_for(&[taken, state.clone()], wall.world.measure)?).await, "the project declares what its kinds name")?;
    ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(state))).await, "declare")?;
    let (_shelf, version) = Shelf::<Entity>::of(defines.wall()).declared(RECORD, record_body(&wall.world)?).map_err(shown)?;
    let declared = defines.defines(&version, &covers).map_err(shown)?;
    let declared_act = applied(pwriter.apply(carry(&project, &declared)?).await, "the project declares the kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared_act, &common::sealer_of(pwriter.wall())).await?;
    let moved = defines.moved(&version, sealed, &covers).map_err(shown)?;
    ok(wall.writer.apply(carry(&wall.world, &moved)?).await, "the wall moves to the kind")?;
    let starting = record_start(&wall.world)?;
    let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start the unit")?;
    let first = done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| String::from("the outcome holds no version of the started unit"))?;
    Ok((lane, wall, starting, first))
}

/// A command that states a fact of `unit` after reading `read`.
fn states(world: &World, unit: base::id::Uuid, text: &str, read: &VersionRow<Read>) -> Result<Command, String> {
    Ok(world.command("states a fact after reading", Vec::new())?.changing(Changing::new(unit).stating(world.fact(text)?)).reading(read))
}

/// The version rows of `unit` in the record, in the order of their numbers.
async fn versions_of(lane: &common::Lane, wall: &Founded, unit: base::id::Uuid) -> Result<Vec<VersionRow<Read>>, String> {
    let mut held: Vec<VersionRow<Read>> =
        rows::<VersionRow<Read>>(&lane.walls, &wall.writer, store::record::state::VersionColumn::Table).await?.into_iter().filter(|row| row.unit() == unit).collect();
    held.sort_by_key(VersionRow::version);
    Ok(held)
}

#[test]
fn correct_a_command_that_read_the_current_version_applies_and_one_that_read_an_older_version_is_refused_with_moved() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        let unit = start.unit();
        // The good case: the unit is at the version read.
        let done = applied(wall.writer.apply(states(&wall.world, unit, "one", &first)?).await, "a command that read the current version")?;
        let second = done.versions().iter().find(|row| row.unit() == unit).cloned().ok_or_else(|| String::from("no version of the unit"))?;
        if second.version() != first.version() + 1 {
            return Err(format!("the unit is at version {}, want {}", second.version(), first.version() + 1));
        }
        // The refusal case: the same first version is now stale.
        denied(wall.writer.apply(states(&wall.world, unit, "two", &first)?).await, moved(), "a command that read the version before the last")?;
        // The version the outcome gave is the one to read again, and the act then applies.
        ok(wall.writer.apply(states(&wall.world, unit, "three", &second)?).await, "a command that read again")?;
        let held = versions_of(&lane, &wall, unit).await?;
        if held.iter().map(VersionRow::version).collect::<Vec<_>>() != vec![1, 2, 3] {
            return Err(format!("the unit's versions are {:?}, want 1, 2, 3 (the stale command wrote none)", held.iter().map(VersionRow::version).collect::<Vec<_>>()));
        }
        Ok(())
    })
}

#[test]
fn correct_a_command_that_read_one_unit_and_changes_another_is_held_to_the_unit_it_read() -> Result<(), String> {
    run(async {
        let (lane, wall, read_unit, read_row) = with_unit().await?;
        let other = record_start(&wall.world)?;
        ok(wall.writer.apply(starts(&wall.world, &other)?).await, "start the other unit")?;
        // Another act moves the unit that was read.
        ok(wall.writer.apply(wall.world.command("moves the read unit", Vec::new())?.changing(Changing::new(read_unit.unit()).stating(wall.world.fact("moved")?))).await, "move the read unit")?;
        let path_only = wall.world.command("changes the other unit", Vec::new())?.changing(Changing::new(other.unit()).stating(wall.world.fact("changed")?)).reading(&read_row);
        denied(wall.writer.apply(path_only).await, moved(), "the unit changed was not the unit read, and the unit read moved")?;
        let held = versions_of(&lane, &wall, other.unit()).await?;
        if held.len() != 1 {
            return Err(format!("the other unit has {} versions, want 1", held.len()));
        }
        Ok(())
    })
}

#[test]
fn connected_a_reading_of_a_unit_or_a_wall_the_record_does_not_hold_is_refused_with_moved() -> Result<(), String> {
    run(async {
        let (_lane, wall, start, first) = with_unit().await?;
        // A unit no record holds.
        let nowhere = VersionRow::<Read>::stored(first.wall(), id::issue(), 1, first.tx(), first.time(), first.leaf()).map_err(shown)?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "x", &nowhere)?).await, moved(), "a reading of a unit the wall does not hold")?;
        // A version of the unit's own number on another wall.
        let elsewhere = VersionRow::<Read>::stored(id::issue(), first.unit(), first.version(), first.tx(), first.time(), first.leaf()).map_err(shown)?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "y", &elsewhere)?).await, moved(), "a reading of another wall's version")?;
        // A version the unit never had.
        let future = VersionRow::<Read>::stored(first.wall(), first.unit(), first.version() + 7, first.tx(), first.time(), first.leaf()).map_err(shown)?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "z", &future)?).await, moved(), "a reading of a version the unit never had")?;
        Ok(())
    })
}

#[test]
fn atomic_a_stale_command_writes_nothing_of_what_it_asks() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let counts = || async { Ok::<_, String>((versions_of(&lane, &wall, start.unit()).await?.len(), common::count(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?)) };
        let before = counts().await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "two", &first)?).await, moved(), "the stale command")?;
        let after = counts().await?;
        if before != after {
            return Err(format!("versions and facts were {before:?} before the stale command and {after:?} after"));
        }
        let facts: Vec<record::fact::FactRow<Read>> = rows(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
        if facts.iter().any(|row| format!("{row:?}").contains("two")) {
            return Err(String::from("the fact the stale command stated is in the record"));
        }
        Ok(())
    })
}

#[test]
fn audited_a_stale_command_is_recorded_as_a_refused_transaction_with_its_code_and_its_reason() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let stale = states(&wall.world, start.unit(), "two", &first)?;
        let transaction = stale.transaction();
        let done = refused(wall.writer.apply(stale).await, moved(), "the stale command")?;
        if done.transaction() != transaction || done.cause().code() != "JG1390" {
            return Err(format!("the refusal names transaction {} and code {}, want {transaction} and JG1390", done.transaction(), done.cause().code()));
        }
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        let recorded = headers.iter().find(|header| header.id() == transaction).ok_or_else(|| String::from("the refused transaction is not recorded"))?;
        if recorded.outcome() != transaction::outcome::Outcome::Refused(moved()) || recorded.reason() != "states a fact after reading" {
            return Err(format!("the recorded transaction is {recorded:?}, want cause {:?} and the reason the caller gave", moved()));
        }
        let act = common::act_node(&lane.walls, &wall.writer, transaction).await?;
        if act.called() == action::operation::Called::NoSingleOne && act.used() != action::node::Used::Nothing {
            return Err(String::from("the refused act records a grant it did not use"));
        }
        Ok(())
    })
}

#[test]
fn enforced_the_gate_is_looked_at_before_the_reading_so_an_agent_with_no_grant_is_refused_for_it_and_not_for_a_stale_read() -> Result<(), String> {
    run(async {
        let (_lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let outsider = Starting::of_version(&wall.world.agent_kind()?).map_err(shown)?.stating(wall.world.active()?);
        ok(wall.writer.apply(starts(&wall.world, &outsider)?).await, "start an agent that holds no grant")?;
        let acting = wall.world.as_agent(&wall.writer, outsider.unit()).await?;
        denied(wall.writer.apply(states(&acting, start.unit(), "two", &first)?).await, common::not_granted(), "no grant, and a stale read: the grant is the first refusal")?;
        Ok(())
    })
}

#[test]
fn deterministic_a_command_stored_and_read_back_keeps_its_readings_and_its_hash_signs_them() -> Result<(), String> {
    run(async {
        let (_lane, wall, start, first) = with_unit().await?;
        let command = states(&wall.world, start.unit(), "one", &first)?;
        let bytes = engine::command::Command::encode(&command).map_err(shown)?;
        let back = engine::command::Command::decode(&bytes).map_err(shown)?;
        if back.hash().map_err(shown)? != command.hash().map_err(shown)? {
            return Err(String::from("the command read back hashes differently from the command stored"));
        }
        if engine::command::Command::encode(&back).map_err(shown)? != bytes {
            return Err(String::from("the command read back stores as other bytes"));
        }
        // A reading of another version is another command: what was signed is the version named.
        let later = VersionRow::<Read>::stored(first.wall(), first.unit(), first.version() + 1, first.tx(), first.time(), first.leaf()).map_err(shown)?;
        let other = states(&wall.world, start.unit(), "one", &later)?;
        let plain = wall.world.command("states a fact after reading", Vec::new())?.changing(Changing::new(start.unit()).stating(wall.world.fact("one")?));
        let same_but_for_the_read = |left: &Command, right: &Command| -> Result<bool, String> { Ok(left.hash().map_err(shown)? == right.hash().map_err(shown)?) };
        if same_but_for_the_read(&command, &other)? || same_but_for_the_read(&command, &plain)? {
            return Err(String::from("a command's hash does not cover its readings"));
        }
        // The same reading, replayed from the stored bytes against a second database, is refused the same way.
        let (_second_lane, second, second_start, second_first) = with_unit().await?;
        ok(second.writer.apply(states(&second.world, second_start.unit(), "one", &second_first)?).await, "move the unit on the second database")?;
        let stored = engine::command::Command::decode(&engine::command::Command::encode(&states(&second.world, second_start.unit(), "two", &second_first)?).map_err(shown)?).map_err(shown)?;
        denied(second.writer.apply(stored).await, moved(), "the stored stale command applied again")?;
        Ok(())
    })
}

#[test]
fn ssot_the_reading_is_made_from_the_row_the_store_holds_and_no_table_keeps_a_copy_of_it() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let held = versions_of(&lane, &wall, start.unit()).await?;
        let current = held.last().cloned().ok_or_else(|| String::from("no version row"))?;
        // A reading made from the row the store gives is as good as one made from an outcome's row.
        ok(wall.writer.apply(states(&wall.world, start.unit(), "two", &current)?).await, "a reading made from the stored row")?;
        // The record holds no copy of the reading: no table of the schema has a column for it.
        let columns = engine::schema::Step::record().filter_map(|step| match step.statement() {
            engine::schema::Statement::Create(table) => Some(format!("{table:?}")),
            engine::schema::Statement::Alter(_) | engine::schema::Statement::Index(_) => None,
        });
        if columns.into_iter().any(|text| text.contains("read_version") || text.contains("expected_version")) {
            return Err(String::from("a table holds a copy of a version read"));
        }
        Ok(())
    })
}

/// What one racing command came to, whichever way the refusal is recorded: its repeat row names the same cause.
fn outcome_is(got: &Result<Outcome, engine::refusal::Refusal>) -> &'static str {
    match got {
        Ok(Outcome::Applied(_)) => "applied",
        Ok(Outcome::Refused(done)) if done.cause() == moved() => "moved",
        Ok(Outcome::Repeated(done)) if done.cause() == moved() => "moved",
        Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => "other",
    }
}

#[test]
fn concurrent_two_writes_that_read_the_same_version_race_and_exactly_one_applies_in_twenty_repeats() -> Result<(), String> {
    run(async {
        let (lane, wall, _start, _first) = with_unit().await?;
        for repeat in 0..20 {
            let starting = record_start(&wall.world)?;
            let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start the unit of the repeat")?;
            let read = done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| String::from("no version"))?;
            let gate = std::sync::Arc::new(tokio::sync::Barrier::new(2));
            let mut racers = Vec::new();
            for name in ["left", "right"] {
                let (writer, command, gate) = (wall.writer.clone(), states(&wall.world, starting.unit(), name, &read)?, std::sync::Arc::clone(&gate));
                racers.push(tokio::spawn(async move {
                    let _wait = gate.wait().await;
                    writer.apply(command).await
                }));
            }
            let mut heard = Vec::new();
            for racer in racers {
                heard.push(outcome_is(&racer.await.map_err(shown)?));
            }
            heard.sort_unstable();
            if heard != vec!["applied", "moved"] {
                return Err(format!("repeat {repeat}: the two writes came to {heard:?}, want one applied and one moved"));
            }
            let held = versions_of(&lane, &wall, starting.unit()).await?;
            if held.len() != 2 {
                return Err(format!("repeat {repeat}: the unit has {} versions, want 2", held.len()));
            }
        }
        Ok(())
    })
}

/// The rows of a unit's record as printed text, so two images compare.
async fn image_of(lane: &common::Lane, wall: &Founded, unit: base::id::Uuid) -> Result<Vec<String>, String> {
    let mut image: Vec<String> = versions_of(lane, wall, unit).await?.iter().map(|row| format!("{row:?}")).collect();
    let facts: Vec<record::fact::FactRow<Read>> = rows(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
    image.extend(facts.iter().map(|row| format!("{row:?}")));
    image.sort();
    Ok(image)
}

#[test]
fn immutable_a_stale_command_changes_no_row_written_before_it() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let before = image_of(&lane, &wall, start.unit()).await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "two", &first)?).await, moved(), "the stale command")?;
        let after = image_of(&lane, &wall, start.unit()).await?;
        if before != after {
            return Err(String::from("a row written before the stale command is not as it was after it"));
        }
        Ok(())
    })
}

#[test]
fn isolated_a_reading_of_another_wall_is_refused_and_the_other_wall_is_left_as_it_was() -> Result<(), String> {
    run(async {
        let (lane, wall, start, _first) = with_unit().await?;
        let other = found(&lane, World::new(), &ALL).await?;
        let theirs: Vec<VersionRow<Read>> = rows(&lane.walls, &other.writer, store::record::state::VersionColumn::Table).await?;
        let foreign = theirs.first().cloned().ok_or_else(|| String::from("the other wall holds no version row"))?;
        let before = theirs.len();
        denied(wall.writer.apply(states(&wall.world, start.unit(), "x", &foreign)?).await, moved(), "a version row of another wall")?;
        let after = common::count(&lane.walls, &other.writer, store::record::state::VersionColumn::Table).await?;
        if i64::try_from(before).map_err(shown)? != after {
            return Err(format!("the other wall held {before} version rows and holds {after}"));
        }
        Ok(())
    })
}

#[test]
fn private_a_refused_stale_command_leaves_no_fact_it_stated_in_the_record() -> Result<(), String> {
    run(async {
        let (lane, wall, start, first) = with_unit().await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let before = common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "a-personal-name-nobody-keeps", &first)?).await, moved(), "the stale command")?;
        let after = common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        let facts: Vec<transaction::fact::Row<'static, Read>> = rows(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        if before != after || facts.iter().any(|row| format!("{row:?}").contains("a-personal-name-nobody-keeps")) {
            return Err(format!("transaction facts were {before} and are {after}, or one holds what the refused command stated"));
        }
        Ok(())
    })
}

/// The host's load average beside a figure, as the first three numbers of the host's own report.
fn host_load() -> Result<String, String> {
    let report = std::fs::read_to_string("/proc/loadavg").map_err(shown)?;
    Ok(report.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
}

#[test]
fn load_acts_that_read_a_version_and_stale_acts_refused_over_one_wall_of_a_thousand_units() -> Result<(), String> {
    run(async {
        use std::io::Write;
        let (_lane, wall, _start, _first) = with_unit().await?;
        let mut units = Vec::new();
        for _each in 0..1_000 {
            let starting = record_start(&wall.world)?;
            let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start a unit")?;
            units.push((starting.unit(), done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| String::from("no version"))?));
        }
        let begun = std::time::Instant::now();
        for (unit, read) in &units {
            ok(wall.writer.apply(states(&wall.world, *unit, "n", read)?).await, "an act that read its version")?;
        }
        let reading = begun.elapsed();
        let begun = std::time::Instant::now();
        for (unit, read) in &units {
            denied(wall.writer.apply(states(&wall.world, *unit, "m", read)?).await, moved(), "a stale act")?;
        }
        let stale = begun.elapsed();
        let begun = std::time::Instant::now();
        for (unit, _read) in &units {
            ok(wall.writer.apply(wall.world.command("states a fact", Vec::new())?.changing(Changing::new(*unit).stating(wall.world.fact("o")?))).await, "an act that reads nothing")?;
        }
        let plain = begun.elapsed();
        writeln!(
            std::io::stdout(),
            "G15 load: 1000 acts that read a version in {:.0} ms ({:.0} a second), 1000 acts that read nothing in {:.0} ms ({:.0} a second), 1000 stale acts refused in {:.0} ms ({:.0} a second); host load average {}",
            reading.as_secs_f64() * 1000.0,
            1000.0 / reading.as_secs_f64(),
            plain.as_secs_f64() * 1000.0,
            1000.0 / plain.as_secs_f64(),
            stale.as_secs_f64() * 1000.0,
            1000.0 / stale.as_secs_f64(),
            host_load()?
        )
        .map_err(shown)?;
        Ok(())
    })
}
