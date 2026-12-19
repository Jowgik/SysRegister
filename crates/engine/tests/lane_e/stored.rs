//! A call and a guarded call stored and read back: the same hash, the same rows and roots when the store's commands are run again,
//! the guard judged again, the call, kind and version named in the stored bytes, and every part of a command written and read.

use crate::common::{World, applied, ok, refused, rows, run, shown};
use crate::scene::{AUCTION, BID, REGISTER, Scene, TAG, auction, guarded, now, register_one, register_two, tag, HOUR};
use action::operation::Operation as Primitive;
use base::fact::FactValue;
use engine::cause::Cause;
use engine::command::{Changing, Command};
use engine::kind_rules::refusal::Rule;
use engine::recorded::row::{CommandColumn, CommandRow};
use engine::recorded::Record;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::Operator;
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;

fn late() -> Cause {
    Cause::Kind(Rule::Unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)))
}

/// A scene whose wall holds the tag kind and the registration at versions 1 and 2, the wall on version 1.
async fn registering() -> Result<(Scene, Vec<unit::shelf::Version<unit::operations::Operation>>), String> {
    let scene = Scene::new().await?;
    let _tag = scene.hold(TAG, tag(&scene.names, Sensitivity::NotSensitive)?).await?;
    let versions = scene.declare_in_project(REGISTER, 2, |version| if version == 1 { register_one(&scene.names) } else { register_two(&scene.names) }).await?;
    scene.take(versions.first().ok_or_else(|| String::from("no version 1"))?).await?;
    Ok((scene, versions))
}

/// A scene whose wall holds the auction kind and the bid kind whose guard holds the act's time below the auction's end.
async fn bidding() -> Result<Scene, String> {
    let scene = Scene::new().await?;
    let _auction = scene.hold(AUCTION, auction(&scene.names, Sensitivity::NotSensitive, false, unit::access::Access::Open)?).await?;
    let _bid = scene.hold(BID, guarded(&scene.names, Scene::before_the_end(scene.names.ends, Operator::LessThan)?)?).await?;
    Ok(scene)
}

/// The stored command of the act `tx`, as its row.
async fn stored_of(scene: &Scene, tx: base::id::Uuid) -> Result<CommandRow<base::mark::Read>, String> {
    let stored: Vec<CommandRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, CommandColumn::Table).await?;
    stored.into_iter().find(|row| row.tx() == tx).ok_or_else(|| String::from("the act has no stored command"))
}

#[test]
fn deterministic_a_wall_with_calls_run_again_from_its_store_gives_the_same_blocks_paths_and_versions_and_each_command_the_same_hash() -> Result<(), String> {
    run(async {
        let (scene, versions) = registering().await?;
        let unit = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        let existing = unit.unit();
        ok(scene.writer.apply(scene.starts(&unit)?).await, "the unit the second call hands in is started by an act")?;
        let first = scene.registers_one(REGISTER, 1, Primitive::Start, "first")?;
        let ran = first.hash().map_err(shown)?;
        let done = applied(scene.writer.apply(first).await, "a call at version 1")?;
        scene.take(versions.get(1).ok_or_else(|| String::from("no version 2"))?).await?;
        let second = scene.registers_two(REGISTER, 2, Primitive::Start, existing, "y")?;
        ok(scene.writer.apply(second).await, "a call at version 2")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?;
        let again = scene.lane.sharing().await?;
        let findings = record.check(&again.walls).await.map_err(shown)?;
        let stored = stored_of(&scene, done.transaction()).await?;
        let same = stored.command().map_err(shown)?.hash().map_err(shown)? == ran;
        println!("[deterministic_a] {} acts run again from the store: {} findings; the stored call's hash equals the hash that ran: {same}", record.acts().len(), findings.len());
        if findings.is_empty() && same { Ok(()) } else { Err(format!("findings {findings:?}; same hash {same}")) }
    })
}

#[test]
fn enforced_a_stored_guarded_call_run_again_is_judged_by_its_guard_and_the_same_start_without_the_call_is_not() -> Result<(), String> {
    run(async {
        let scene = bidding().await?;
        let soon = now()?.saturating_add(HOUR);
        ok(scene.writer.apply(scene.bids(BID, &[soon])?).await, "a bid before the auction's end")?;
        let past = now()?.saturating_sub(HOUR);
        let command = scene.bids(BID, &[past])?;
        let done = refused(scene.writer.apply(command).await, late(), "a bid after the auction's end")?;
        let record = Record::read(&scene.lane.walls, &scene.writer).await.map_err(shown)?;
        let again = scene.lane.sharing().await?;
        let findings = record.check(&again.walls).await.map_err(shown)?;
        let read_back = stored_of(&scene, done.transaction()).await?.command().map_err(shown)?;
        // The control: the same unit started with no call, which is what the old encoding stored, is applied: no guard judges it.
        let bare = scene.world.command("starts with no call", Vec::new())?.starting(scene.opened(&scene.auction_one()?)?.stating(crate::scene::time(scene.names.ends, past)?));
        ok(scene.writer.apply(bare).await, "the same start with no call")?;
        let names = format!("{read_back:?}").contains("calling: Kind");
        println!("[enforced_a] the stored acts run again: {} findings, the late bid refused again by its guard; the stored command names its call: {names}; the same start with no call was applied", findings.len());
        if findings.is_empty() && names { Ok(()) } else { Err(format!("findings {findings:?}; the stored command names its call: {names}")) }
    })
}

#[test]
fn audited_a_stored_act_names_its_call_its_kind_its_version_its_grant_and_its_arguments() -> Result<(), String> {
    run(async {
        let (scene, versions) = registering().await?;
        let unit = scene.opened(&scene.tag_one(Sensitivity::NotSensitive)?)?;
        let existing = unit.unit();
        ok(scene.writer.apply(scene.starts(&unit)?).await, "the unit the second call hands in is started by an act")?;
        let first = applied(scene.writer.apply(scene.registers_one(REGISTER, 1, Primitive::Start, "first")?).await, "a call at version 1")?;
        scene.take(versions.get(1).ok_or_else(|| String::from("no version 2"))?).await?;
        let second = applied(scene.writer.apply(scene.registers_two(REGISTER, 2, Primitive::Start, existing, "y")?).await, "a call at version 2")?;
        let (one, two) = (stored_of(&scene, first.transaction()).await?.command().map_err(shown)?, stored_of(&scene, second.transaction()).await?.command().map_err(shown)?);
        let (one, two) = (format!("{one:?}"), format!("{two:?}"));
        let named = |shown: &str, version: &str| shown.contains("calling: Kind") && shown.contains("name: \"register\"") && shown.contains(version) && shown.contains("grant: Start") && shown.contains("\"name\"");
        let (first_named, second_named) = (named(&one, "version: 1"), named(&two, "version: 2"));
        println!("[audited_a] the stored act of version 1 names kind, version 1, grant and arguments: {first_named}; the stored act of version 2 names version 2: {second_named}");
        if first_named && second_named { Ok(()) } else { Err(format!("{one}\n{two}")) }
    })
}

/// A command with every kind of part a command can hold that a caller builds without a database: a call, a start, a change, a path,
/// a key that begins and a key that ends, a fact each of the act's three owners states, and a join.
fn whole(world: &World) -> Result<Command, String> {
    let key = world.origin_key()?.public();
    let moves = vec![record::path::Move::declared(world.measure, 5, base::id::issue(), base::id::issue()).map_err(shown)?];
    let started = crate::scene::started(&unit::shelf::Shelf::<unit::records::Entity>::of(base::id::issue()).declared(TAG, tag(&crate::scene::Names::new(), Sensitivity::NotSensitive)?).map_err(shown)?.1)?.stating(crate::scene::text(base::id::issue(), "open")?);
    let command = world.command("holds every part", moves)?.starting(started).changing(Changing::new(base::id::issue()).stating(crate::scene::text(base::id::issue(), "x")?));
    let command = command.beginning_key(key).ending_key(base::id::issue());
    command.calling(REGISTER, 3, Primitive::Start, &[("name", FactValue::text("a name").map_err(shown)?), ("when", FactValue::time(7).map_err(shown)?)]).map_err(shown)
}

#[test]
fn deterministic_b_a_command_holding_every_part_reads_back_with_the_same_hash_and_the_same_bytes() -> Result<(), String> {
    run(async {
        let world = World::generic();
        let command = whole(&world)?;
        let put = engine::command::Command::encode(&command).map_err(shown)?;
        let back = engine::command::Command::decode(&put).map_err(shown)?;
        let (ran, again) = (command.hash().map_err(shown)?, back.hash().map_err(shown)?);
        let rewritten = engine::command::Command::encode(&back).map_err(shown)?;
        let (names, keys) = (format!("{back:?}").contains("calling: Kind"), format!("{back:?}").matches("Begin(").count() == 1 && format!("{back:?}").matches("End(").count() == 1);
        println!("[deterministic_b] {} bytes; the hash read back equals the hash that ran: {}; the bytes written again equal the bytes read: {}; call kept: {names}; both key changes kept: {keys}", put.len(), ran == again, rewritten == put);
        if ran == again && rewritten == put && names && keys { Ok(()) } else { Err(String::from("a part of the command was not stored or read back")) }
    })
}

#[test]
fn correct_a_stored_call_with_a_grant_no_operation_has_or_cut_short_or_with_bytes_after_it_is_refused_beside_the_good_one() -> Result<(), String> {
    run(async {
        let world = World::generic();
        let command = world.command("calls", Vec::new())?.calling(REGISTER, 1, Primitive::Start, &[]).map_err(shown)?;
        let put = engine::command::Command::encode(&command).map_err(shown)?;
        let good = engine::command::Command::decode(&put).map_err(shown)?;
        let kept = good.hash().map_err(shown)? == command.hash().map_err(shown)?;
        // The call ends the bytes: its grant is the 8 bytes before the argument count of 4.
        let mut grant_unknown = put.clone();
        let at = grant_unknown.len().saturating_sub(12);
        for (place, byte) in grant_unknown.iter_mut().skip(at).take(8).zip(99_i64.to_be_bytes()) {
            *place = byte;
        }
        let mut trailing = put.clone();
        trailing.push(0);
        let cut: Vec<u8> = put.iter().copied().take(put.len().saturating_sub(1)).collect();
        let refusals = (engine::command::Command::decode(&grant_unknown).err(), engine::command::Command::decode(&trailing).err(), engine::command::Command::decode(&cut).err());
        println!("[correct_a] a grant number no operation has: {:?}; a byte after the end: {:?}; one byte short: {:?}", refusals.0, refusals.1, refusals.2);
        if kept && refusals.0.is_some() && refusals.1.is_some() && refusals.2.is_some() { Ok(()) } else { Err(format!("{refusals:?}")) }
    })
}
