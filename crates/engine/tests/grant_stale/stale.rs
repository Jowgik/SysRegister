//! A command names the unit versions it read (`Command::reading`); the writer refuses it, writing nothing but its refusal, when a
//! unit is no longer at the version read (`ReadRefusal::Moved`, JG1390).

use unit::records::Stateful;
use crate::common::{StaleWorld, self, Founded, World, applied, found, lane, ok, refused, denied, rows, run};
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
use support::failure::Failure;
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
fn record_body(world: &World) -> Result<Entity, Failure> {
    Ok(Entity::new(RECORD_STATE, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.with(world.attribute, Sensitivity::NotSensitive))?)
}

/// A start of a unit of the kind `RECORD`, a kind version the wall holds: its sides are the kind's, in its first state.
fn record_start(world: &World) -> Result<Starting, Failure> {
    let open = FactValue::text(text::parse("open")?)?;
    let kind = Shelf::<Entity>::of(Uuid::nil()).declared(RECORD, record_body(world)?)?.1;
    Ok(Starting::of_version(&kind)?.stating(FactAsk::new(RECORD_STATE, open, Stance::Assert)).stating(world.fact("a name")?))
}

/// A command that starts `starting`.
fn starts(world: &World, starting: &Starting) -> Result<Command, Failure> {
    Ok(world.command("start", Vec::new())?.starting(starting.clone()))
}

/// A wall that holds the kind `RECORD` and its attributes declared, and one unit started: the unit's first version, as the outcome gave it.
async fn with_unit() -> Result<(common::Lane, Founded, Starting, VersionRow<Read>), Failure> {
    let lane = lane().await?;
    let (project, pwriter, defines) = lane.found_project(World::new(), Clock::System).await?;
    let wall = crate::scope::found_lane(&lane, &defines, World::new(), &ALL, Vec::new()).await?;
    let state = FactDeclaration::parse(&RECORD_STATE.to_string(), &World::any_text())?;
    let taken = FactDeclaration::parse(&wall.world.attribute.to_string(), &World::any_text())?;
    let covers = [taken.clone(), state.clone()];
    ok(pwriter.apply(project.declaring_for(&[taken, state.clone()], wall.world.measure)?).await, "the project declares what its kinds name")?;
    ok(wall.writer.apply(wall.world.bootstrap()?.declaring(Declare::Fact(state))).await, "declare")?;
    let (_shelf, version) = Shelf::<Entity>::of(defines.wall()).declared(RECORD, record_body(&wall.world)?)?;
    let declared = defines.defines(&version, &covers)?;
    let declared_act = applied(pwriter.apply(carry(&project, &declared)?).await, "the project declares the kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, declared_act, &common::sealer_of(pwriter.wall())).await?;
    let moved = defines.moved(&version, sealed, &covers)?;
    ok(wall.writer.apply(carry(&wall.world, &moved)?).await, "the wall moves to the kind")?;
    let starting = record_start(&wall.world)?;
    let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start the unit")?;
    let first = done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| Failure::missing("version of the started unit in the outcome", &(starting.unit(), done.versions())))?;
    Ok((lane, wall, starting, first))
}

/// A command that states a fact of `unit` after reading `read`.
fn states(world: &World, unit: Uuid, text: &str, read: &VersionRow<Read>) -> Result<Command, Failure> {
    Ok(world.command("states a fact after reading", Vec::new())?.changing(Changing::new(unit).stating(world.fact(text)?)).reading(read))
}

/// The version rows of `unit` in the record, in the order of their numbers.
async fn versions_of(lane: &common::Lane, wall: &Founded, unit: Uuid) -> Result<Vec<VersionRow<Read>>, Failure> {
    let mut held: Vec<VersionRow<Read>> =
        rows::<VersionRow<Read>>(&lane.walls, &wall.writer, store::record::state::VersionColumn::Table).await?.into_iter().filter(|row| row.unit() == unit).collect();
    held.sort_by_key(VersionRow::version);
    Ok(held)
}

#[test]
fn correct_a_command_that_read_the_current_version_applies_and_one_that_read_an_older_version_is_refused_with_moved() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        let unit = start.unit();
        // The good case: the unit is at the version read.
        let done = applied(wall.writer.apply(states(&wall.world, unit, "one", &first)?).await, "a command that read the current version")?;
        let second = done.versions().iter().find(|row| row.unit() == unit).cloned().ok_or_else(|| Failure::missing("version of the unit in the outcome", &(unit, done.versions())))?;
        if second.version() != first.version() + 1 {
            return Err(Failure::unequal("the unit's version", &(first.version() + 1), &second.version()));
        }
        // The refusal case: the same first version is now stale.
        denied(wall.writer.apply(states(&wall.world, unit, "two", &first)?).await, &moved(), "a command that read the version before the last")?;
        // The version the outcome gave is the one to read again, and the act then applies.
        ok(wall.writer.apply(states(&wall.world, unit, "three", &second)?).await, "a command that read again")?;
        let held = versions_of(&lane, &wall, unit).await?;
        if held.iter().map(VersionRow::version).collect::<Vec<_>>() != vec![1, 2, 3] {
            return Err(Failure::unequal("the unit's versions, the stale command writing none", &[1, 2, 3], &held.iter().map(VersionRow::version).collect::<Vec<_>>()));
        }
        Ok(())
    })
}

#[test]
fn correct_a_command_that_read_one_unit_and_changes_another_is_held_to_the_unit_it_read() -> Result<(), Failure> {
    run(async {
        let (lane, wall, read_unit, read_row) = Box::pin(with_unit()).await?;
        let other = record_start(&wall.world)?;
        ok(wall.writer.apply(starts(&wall.world, &other)?).await, "start the other unit")?;
        // Another act moves the unit that was read.
        ok(wall.writer.apply(wall.world.command("moves the read unit", Vec::new())?.changing(Changing::new(read_unit.unit()).stating(wall.world.fact("moved")?))).await, "move the read unit")?;
        let path_only = wall.world.command("changes the other unit", Vec::new())?.changing(Changing::new(other.unit()).stating(wall.world.fact("changed")?)).reading(&read_row);
        denied(wall.writer.apply(path_only).await, &moved(), "the unit changed was not the unit read, and the unit read moved")?;
        let held = versions_of(&lane, &wall, other.unit()).await?;
        if held.len() != 1 {
            return Err(Failure::unequal("the count of the other unit's versions", &1_usize, &held.len()));
        }
        Ok(())
    })
}

#[test]
fn connected_a_reading_of_a_unit_or_a_wall_the_record_does_not_hold_is_refused_with_moved() -> Result<(), Failure> {
    run(async {
        let (_lane, wall, start, first) = Box::pin(with_unit()).await?;
        // A unit no record holds.
        let nowhere = VersionRow::<Read>::stored(first.wall(), id::issue(), 1, first.tx(), first.time(), first.leaf())?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "x", &nowhere)?).await, &moved(), "a reading of a unit the wall does not hold")?;
        // A version of the unit's own number on another wall.
        let elsewhere = VersionRow::<Read>::stored(id::issue(), first.unit(), first.version(), first.tx(), first.time(), first.leaf())?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "y", &elsewhere)?).await, &moved(), "a reading of another wall's version")?;
        // A version the unit never had.
        let future = VersionRow::<Read>::stored(first.wall(), first.unit(), first.version() + 7, first.tx(), first.time(), first.leaf())?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "z", &future)?).await, &moved(), "a reading of a version the unit never had")?;
        Ok(())
    })
}

#[test]
fn atomic_a_stale_command_writes_nothing_of_what_it_asks() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let counts = || async { Ok::<_, Failure>((versions_of(&lane, &wall, start.unit()).await?.len(), common::count(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?)) };
        let before = counts().await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "two", &first)?).await, &moved(), "the stale command")?;
        let after = counts().await?;
        if before != after {
            return Err(Failure::unequal("the counts of versions and facts after the stale command", &before, &after));
        }
        let facts: Vec<record::fact::FactRow<Read>> = rows(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
        if facts.iter().any(|row| format!("{row:?}").contains("two")) {
            return Err(Failure::unequal("the facts in the record", "none stating \"two\", which the stale command stated", &facts));
        }
        Ok(())
    })
}

#[test]
fn audited_a_stale_command_is_recorded_as_a_refused_transaction_with_its_code_and_its_reason() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let stale = states(&wall.world, start.unit(), "two", &first)?;
        let transaction = stale.transaction();
        let done = refused(wall.writer.apply(stale).await, &moved(), "the stale command")?;
        if done.transaction() != transaction || done.cause().code() != "JG1390" {
            return Err(Failure::unequal("the transaction and the code the refusal names", &(transaction, "JG1390"), &(done.transaction(), done.cause().code())));
        }
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&lane.walls, &wall.writer, store::transaction::Column::Table).await?;
        let recorded = headers.iter().find(|header| header.id() == transaction).ok_or_else(|| Failure::missing("record of the refused transaction", &(transaction, &headers)))?;
        if recorded.outcome() != transaction::outcome::Outcome::Refused(moved()) || recorded.reason() != "states a fact after reading" {
            return Err(Failure::unequal("the outcome and the reason of the recorded transaction", &(transaction::outcome::Outcome::Refused(moved()), "states a fact after reading"), recorded));
        }
        let act = common::act_node(&lane.walls, &wall.writer, transaction).await?;
        if act.called() == action::operation::Called::NoSingleOne && act.used() != action::node::Used::Nothing {
            return Err(Failure::unequal("the grant a refused act of no single operation records", &action::node::Used::Nothing, &act.used()));
        }
        Ok(())
    })
}

#[test]
fn enforced_the_gate_is_looked_at_before_the_reading_so_an_agent_with_no_grant_is_refused_for_it_and_not_for_a_stale_read() -> Result<(), Failure> {
    run(async {
        let (_lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let outsider = Starting::of_version(&wall.world.agent_kind()?)?.stating(wall.world.active()?);
        ok(wall.writer.apply(starts(&wall.world, &outsider)?).await, "start an agent that holds no grant")?;
        let acting = wall.world.as_agent(&wall.writer, outsider.unit()).await?;
        denied(wall.writer.apply(states(&acting, start.unit(), "two", &first)?).await, &common::not_granted(), "no grant, and a stale read: the grant is the first refusal")?;
        Ok(())
    })
}

#[test]
fn deterministic_a_command_stored_and_read_back_keeps_its_readings_and_its_hash_signs_them() -> Result<(), Failure> {
    run(async {
        let (_lane, wall, start, first) = Box::pin(with_unit()).await?;
        let command = states(&wall.world, start.unit(), "one", &first)?;
        let bytes = Command::encode(&command)?;
        let back = Command::decode(&bytes)?;
        let (read_hash, hash) = (back.hash()?, command.hash()?);
        if read_hash != hash {
            return Err(Failure::unequal("the hash of the command read back", &hash, &read_hash));
        }
        let again = Command::encode(&back)?;
        if again != bytes {
            return Err(Failure::unequal("the bytes the command read back stores as", &bytes, &again));
        }
        // A reading of another version is another command: what was signed is the version named.
        let later = VersionRow::<Read>::stored(first.wall(), first.unit(), first.version() + 1, first.tx(), first.time(), first.leaf())?;
        let other = states(&wall.world, start.unit(), "one", &later)?;
        let plain = wall.world.command("states a fact after reading", Vec::new())?.changing(Changing::new(start.unit()).stating(wall.world.fact("one")?));
        let same_but_for_the_read = |left: &Command, right: &Command| -> Result<bool, Failure> { Ok(left.hash()? == right.hash()?) };
        if same_but_for_the_read(&command, &other)? || same_but_for_the_read(&command, &plain)? {
            return Err(Failure::unequal("the hashes of a command by its reading, another reading and none", "three apart", &(command.hash()?, other.hash()?, plain.hash()?)));
        }
        // The same reading, replayed from the stored bytes against a second database, is refused the same way.
        let (_second_lane, second, second_start, second_first) = Box::pin(with_unit()).await?;
        ok(second.writer.apply(states(&second.world, second_start.unit(), "one", &second_first)?).await, "move the unit on the second database")?;
        let stored = Command::decode(&Command::encode(&states(&second.world, second_start.unit(), "two", &second_first)?)?)?;
        denied(second.writer.apply(stored).await, &moved(), "the stored stale command applied again")?;
        Ok(())
    })
}

#[test]
fn ssot_the_reading_is_made_from_the_row_the_store_holds_and_no_table_keeps_a_copy_of_it() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let held = versions_of(&lane, &wall, start.unit()).await?;
        let current = held.last().cloned().ok_or_else(|| Failure::missing("version row of the unit", &start.unit()))?;
        // A reading made from the row the store gives is as good as one made from an outcome's row.
        ok(wall.writer.apply(states(&wall.world, start.unit(), "two", &current)?).await, "a reading made from the stored row")?;
        // The record holds no copy of the reading: no table of the schema has a column for it.
        let columns = engine::schema::Step::record().filter_map(|step| match step.statement() {
            engine::schema::Statement::Create(table) => Some(format!("{table:?}")),
            engine::schema::Statement::Alter(_) | engine::schema::Statement::Index(_) => None,
        });
        let copies: Vec<String> = columns.into_iter().filter(|text| text.contains("read_version") || text.contains("expected_version")).collect();
        if !copies.is_empty() {
            return Err(Failure::standing("table that holds a copy of a version read", &copies));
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
fn concurrent_two_writes_that_read_the_same_version_race_and_exactly_one_applies_in_twenty_repeats() -> Result<(), Failure> {
    run(async {
        let (lane, wall, _start, _first) = Box::pin(with_unit()).await?;
        for repeat in 0_i32..20_i32 {
            let starting = record_start(&wall.world)?;
            let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start the unit of the repeat")?;
            let read = done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| Failure::missing("version of the started unit in the outcome", &(starting.unit(), done.versions())))?;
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
                heard.push(outcome_is(&racer.await?));
            }
            heard.sort_unstable();
            if heard != vec!["applied", "moved"] {
                return Err(Failure::unequal("what the two writes came to", &["applied", "moved"], &heard).within(&("repeat", repeat)));
            }
            let held = versions_of(&lane, &wall, starting.unit()).await?;
            if held.len() != 2 {
                return Err(Failure::unequal("the count of the unit's versions", &2_usize, &held.len()).within(&("repeat", repeat)));
            }
        }
        Ok(())
    })
}

/// The rows of a unit's record as printed text, so two images compare.
async fn image_of(lane: &common::Lane, wall: &Founded, unit: Uuid) -> Result<Vec<String>, Failure> {
    let mut image: Vec<String> = versions_of(lane, wall, unit).await?.iter().map(|row| format!("{row:?}")).collect();
    let facts: Vec<record::fact::FactRow<Read>> = rows(&lane.walls, &wall.writer, store::record::fact::FactColumn::Table).await?;
    image.extend(facts.iter().map(|row| format!("{row:?}")));
    image.sort();
    Ok(image)
}

#[test]
fn immutable_a_stale_command_changes_no_row_written_before_it() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let before = image_of(&lane, &wall, start.unit()).await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "two", &first)?).await, &moved(), "the stale command")?;
        let after = image_of(&lane, &wall, start.unit()).await?;
        if before != after {
            return Err(Failure::unequal("the rows written before the stale command, after it", &before, &after));
        }
        Ok(())
    })
}

#[test]
fn isolated_a_reading_of_another_wall_is_refused_and_the_other_wall_is_left_as_it_was() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, _first) = Box::pin(with_unit()).await?;
        let other = found(&lane, World::new(), &ALL).await?;
        let theirs: Vec<VersionRow<Read>> = rows(&lane.walls, &other.writer, store::record::state::VersionColumn::Table).await?;
        let foreign = theirs.first().cloned().ok_or_else(|| Failure::missing("version row of the other wall", &other.world.wall))?;
        let before = theirs.len();
        denied(wall.writer.apply(states(&wall.world, start.unit(), "x", &foreign)?).await, &moved(), "a version row of another wall")?;
        let after = common::count(&lane.walls, &other.writer, store::record::state::VersionColumn::Table).await?;
        if i64::try_from(before)? != after {
            return Err(Failure::unequal("the count of the other wall's version rows", &before, &after));
        }
        Ok(())
    })
}

#[test]
fn private_a_refused_stale_command_leaves_no_fact_it_stated_in_the_record() -> Result<(), Failure> {
    run(async {
        let (lane, wall, start, first) = Box::pin(with_unit()).await?;
        ok(wall.writer.apply(states(&wall.world, start.unit(), "one", &first)?).await, "move the unit")?;
        let before = common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        denied(wall.writer.apply(states(&wall.world, start.unit(), "a-personal-name-nobody-keeps", &first)?).await, &moved(), "the stale command")?;
        let after = common::count(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        let facts: Vec<transaction::fact::Row<'static, Read>> = rows(&lane.walls, &wall.writer, store::transaction::fact::Column::Table).await?;
        let kept = facts.iter().any(|row| format!("{row:?}").contains("a-personal-name-nobody-keeps"));
        if before != after || kept {
            return Err(Failure::unequal("the count of transaction facts, and whether one holds what the refused command stated", &(before, false), &(after, kept)));
        }
        Ok(())
    })
}

/// The host's load average beside a figure, as the first three numbers of the host's own report.
fn host_load() -> Result<String, Failure> {
    let report = std::fs::read_to_string("/proc/loadavg").map_err(|why| Failure::file(std::path::Path::new("/proc/loadavg"), why))?;
    Ok(report.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
}

#[test]
fn load_acts_that_read_a_version_and_stale_acts_refused_over_one_wall_of_a_thousand_units() -> Result<(), Failure> {
    run(async {
        use std::io::Write;
        let (_lane, wall, _start, _first) = Box::pin(with_unit()).await?;
        let mut units = Vec::new();
        for _each in 0_i32..1_000_i32 {
            let starting = record_start(&wall.world)?;
            let done = applied(wall.writer.apply(starts(&wall.world, &starting)?).await, "start a unit")?;
            units.push((starting.unit(), done.versions().iter().find(|row| row.unit() == starting.unit()).cloned().ok_or_else(|| Failure::missing("version of the started unit in the outcome", &(starting.unit(), done.versions())))?));
        }
        let begun = std::time::Instant::now();
        for (unit, read) in &units {
            ok(wall.writer.apply(states(&wall.world, *unit, "n", read)?).await, "an act that read its version")?;
        }
        let reading = begun.elapsed();
        let begun = std::time::Instant::now();
        for (unit, read) in &units {
            denied(wall.writer.apply(states(&wall.world, *unit, "m", read)?).await, &moved(), "a stale act")?;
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
            reading.as_secs_f64() * 1000.0_f64,
            1000.0_f64 / reading.as_secs_f64(),
            plain.as_secs_f64() * 1000.0_f64,
            1000.0_f64 / plain.as_secs_f64(),
            stale.as_secs_f64() * 1000.0_f64,
            1000.0_f64 / stale.as_secs_f64(),
            host_load()?
        )?;
        Ok(())
    })
}
