//! The act path of a unit's mod (founder-rulings.md, 2026-11-19, "do A", answering "where a unit's mod of its kind is recorded"):
//! an act starts a unit under a kind property that carries its mod (`Under::modded`), the writer judges the mod by
//! `judge::carried_mod` against the version in force before the start is written, the start row holds it, the stored command holds
//! it, and a replay of the record on a second database writes the same rows. Each check runs through the writer on a database of its
//! own on the server `DATABASE_URL` names, is named by its bar and returns `Result<(), Failure>`, no assert macro (clippy.toml).

use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, FactAsk, Starting};
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::recorded::Record;
use engine::walls::Walls;
use engine::writer::Writer;
use record::fact::Stance;
use record::start::Start;
use std::collections::BTreeMap;
use std::sync::Arc;
use unit::mods::Mod;
use unit::records::Entity;
use unit::shelf::{Shelf, Version};
use engine::command::Changing;
use record::state::VersionRow;
use std::time::Instant;
use transaction::Header;

use fixture::lane::{Lane, found, lane_under};
use fixture::outcome::{ok, refused_by, run, said};
use support::failure::Failure;
use fixture::carry::Carrier as _;
use fixture::sealed::Sealed;
use fixture::world::World;
use fixture::lane::start_rows;

const KIND: &str = "listing";

/// What the world of the mod checks holds beside the fixture's: the units it starts state their state by the world's attribute.
trait ModWorld: Sized {

    /// A start of a "listing" unit, `start` made by `Starting::of_version` or `Starting::of_mod`, stating its first state.
    fn starts_listing(&self, start: Starting) -> Result<(Starting, Command), Failure>;
}

impl ModWorld for World {

    fn starts_listing(&self, start: Starting) -> Result<(Starting, Command), Failure> {
        let starting = start.stating(FactAsk::new(self.attribute, FactValue::text("open")?, Stance::Assert));
        Ok((starting.clone(), self.command("starts a listing", Vec::new())?.starting(starting)))
    }
}

/// The kind "listing": open, then sold or held.
fn listing(state: Uuid) -> Result<Entity, Failure> {
    fixture::listing::listing(state, &[("open", "sold"), ("open", "held")])
}

/// The body of the mod of "listing" that drops the step to held: it allows less.
fn tightened(state: Uuid) -> Result<Entity, Failure> {
    fixture::listing::listing(state, &[("open", "sold")])
}

/// A wall founded on `lane`, in a project founded first, its state declared and version 1 of "listing" carried in: the writer and that
/// version.
async fn founded(lane: &Lane, world: &mut World) -> Result<(Writer, Version<Entity>), Failure> {
    let wall = Box::pin(found(lane, world.clone(), &engine::grant::operations().collect::<Vec<_>>())).await?;
    let project = *wall.project.ok_or_else(|| Failure::missing("the project whose kinds the wall moves to", "the founded wall"))?;
    let defines = wall.defines.ok_or_else(|| Failure::missing("the project wall that defines the kinds the wall moves to", "the founded wall"))?;
    *world = wall.world;
    let version = Shelf::<Entity>::of(world.project).declared(KIND, listing(world.attribute)?)?.1;
    let mut command = project.world.command("declares a kind version", Vec::new())?;
    for fact in defines.defines(&version,&project.world.standing_declarations()?)?.facts()? {
        command = command.action_stating(fact);
    }
    let sealed = Sealed::new();
    sealed.declared(&lane.walls, &project.writer, command, &version, "the project declares a kind version").await?;
    ok(wall.writer.apply(world.carries(&version, sealed.of(&version)?)?).await, "the wall moves to listing")?;
    Ok((wall.writer, version))
}

/// The mod a unit's start row holds: its class and body, or none.
async fn held_mod(walls: &Walls, writer: &Writer, unit: Uuid) -> Result<Option<(i64, Vec<u8>)>, Failure> {
    let rows = start_rows(walls, writer).await?;
    let row = rows.iter().find(|row| row.unit() == unit).ok_or_else(|| Failure::missing("the start row of this unit", &unit))?;
    Ok(match row.under().modding() {
        record::start::Modding::Modded(modded) => Some((modded.class(), modded.body().to_owned())),
        record::start::Modding::Unmodded => None,
    })
}

/// The mod of `base` that holds a unit to the tightened body.
fn tightening(base: &Version<Entity>, state: Uuid) -> Result<Mod<Entity>, Failure> {
    Ok(Mod::of(base, tightened(state)?)?)
}

#[test]
fn correct_an_act_starting_a_unit_with_a_mod_of_its_kind_writes_the_mod_in_its_start_row_and_one_with_none_writes_none() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let made = tightening(&base, world.attribute)?;
        let (modded, command) = world.starts_listing(Starting::of_mod(&made)?)?;
        ok(writer.apply(command).await, "a start with a mod of the kind in force")?;
        let (plain, command) = world.starts_listing(Starting::of_version(&base)?)?;
        ok(writer.apply(command).await, "a start with no mod")?;
        let held = held_mod(walls, &writer, modded.unit()).await?;
        let none = held_mod(walls, &writer, plain.unit()).await?;
        let want = Some((made.class().number(), made.encoded()));
        support::say!("correct: the modded start row holds {held:?}; the plain one {none:?}");
        if held == want && none.is_none() { Ok(()) } else { Err(Failure::unequal("the mods the two start rows hold", &(want, "none"), &(held, none))) }
    })
}

#[test]
fn deterministic_a_replay_of_an_act_that_started_a_modded_unit_gives_the_same_rows() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let made = tightening(&base, world.attribute)?;
        let (modded, command) = world.starts_listing(Starting::of_mod(&made)?)?;
        ok(writer.apply(command).await, "a start with a mod of the kind in force")?;
        if held_mod(walls, &writer, modded.unit()).await?.is_none() {
            return Err(Failure::missing("a mod in the start row of this unit", &modded.unit()));
        }
        let record = Record::read(walls, &writer).await?;
        let other = lane_under(16, Arc::clone(&keys)).await?;
        let found = record.check(&other.walls).await?;
        support::say!("deterministic: the replay of the record on a second database names {} differences", found.len());
        if found.is_empty() { Ok(()) } else { Err(Failure::unequal("what the replay names as differing from the record", &"nothing", &found)) }
    })
}

/// The wrong mod: the tightened body as a mod of a version of a kind the project declared and the wall never took, made by
/// `Starting::of_mod` from the typed mod. A mod of another class than its kind's has no maker (a must-not-compile program,
/// `a-start-of-another-class-of-unit-mod-is-no-start`), so this is the wrong mod a typed door builds.
fn unheld(state: Uuid) -> Result<Starting, Failure> {
    let kind = Shelf::<Entity>::of(id::issue()).declared("unheld", listing(state)?)?.1;
    Ok(Starting::of_mod(&Mod::of(&kind, tightened(state)?)?)?)
}

/// The right mod: the tightened body under its own class.
fn rightly(base: &Version<Entity>, state: Uuid) -> Result<Starting, Failure> {
    Ok(Starting::of_mod(&tightening(base, state)?)?)
}

/// A start of a "listing" unit under `kind` with no command of its own, to be carried beside others in one act.
fn listed(world: &World, start: Starting) -> Result<Starting, Failure> {
    Ok(start.stating(FactAsk::new(world.attribute, FactValue::text("open")?, Stance::Assert)))
}

#[test]
fn immutable_a_modded_units_start_row_is_unchanged_by_its_later_change_which_is_a_new_version() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let (modded, command) = world.starts_listing(rightly(&base, world.attribute)?)?;
        ok(writer.apply(command).await, "a modded start")?;
        let before: Vec<String> = start_rows(walls, &writer).await?.iter().filter(|row| row.unit() == modded.unit()).map(|row| format!("{row:?}")).collect();
        let change = Changing::new(modded.unit()).stating(FactAsk::new(world.attribute, FactValue::text("sold")?, Stance::Assert));
        ok(writer.apply(world.command("sells the listing", Vec::new())?.changing(change)).await, "the modded unit changes")?;
        let after: Vec<String> = start_rows(walls, &writer).await?.iter().filter(|row| row.unit() == modded.unit()).map(|row| format!("{row:?}")).collect();
        let versions: Vec<VersionRow<Read>> = walls.select(&writer, &engine::read::Read::<VersionRow<Read>>::of()?).await?;
        let numbers: Vec<i64> = versions.iter().filter(|row| row.unit() == modded.unit()).map(VersionRow::<Read>::version).collect();
        support::say!("immutable: the start row is the same before and after the change: {}; the unit's versions {numbers:?}", before == after);
        if before.len() == 1 && before == after && numbers == [1, 2] { Ok(()) } else { Err(Failure::unequal("the one start row before and after, and the versions of the unit", &(&before, [1_i32, 2_i32]), &(&after, numbers))) }
    })
}

#[test]
fn ssot_the_mod_a_start_row_holds_is_the_one_the_act_carried_and_the_replay_rebuilds_it_from_the_stored_command_alone() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let made = tightening(&base, world.attribute)?;
        let (modded, command) = world.starts_listing(rightly(&base, world.attribute)?)?;
        ok(writer.apply(command).await, "a modded start")?;
        let held = held_mod(walls, &writer, modded.unit()).await?;
        let record = Record::read(walls, &writer).await?;
        let found = record.check(&lane_under(16, Arc::clone(&keys)).await?.walls).await?;
        let want = Some((made.class().number(), made.encoded()));
        support::say!("ssot: the start row holds {held:?}; the replay from the stored commands names {} differences", found.len());
        if held == want && found.is_empty() { Ok(()) } else { Err(Failure::unequal("the mod the start row holds, and what the replay names as differing", &(want, "nothing"), &(held, found))) }
    })
}

#[test]
fn connected_a_modded_start_of_a_kind_the_wall_does_not_hold_is_refused_unit_of_no_kind_in_force_beside_one_it_holds() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let (_held, command) = world.starts_listing(rightly(&base, world.attribute)?)?;
        ok(writer.apply(command).await, "a modded start of the kind the wall holds")?;
        let (_unheld, command) = world.starts_listing(unheld(world.attribute)?)?;
        let got = writer.apply(command).await;
        support::say!("connected: a modded start of a kind the wall does not hold is {}", said(&got));
        if refused_by(&got, &Cause::Kind(Rule::UnitOfNoKindInForce)) { Ok(()) } else { Err(Failure::unrefused(&Rule::UnitOfNoKindInForce, &got)) }
    })
}

#[test]
fn enforced_a_wrong_mod_is_refused_by_the_writer_alone_and_beside_a_right_one_in_one_act_which_starts_neither() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let (_alone, command) = world.starts_listing(unheld(world.attribute)?)?;
        let alone = writer.apply(command).await;
        let (right, mixed) = world.starts_listing(rightly(&base, world.attribute)?)?;
        let wrong = listed(&world, unheld(world.attribute)?)?;
        let together = writer.apply(mixed.starting(wrong.clone())).await;
        let units: Vec<Uuid> = start_rows(walls, &writer).await?.iter().map(Start::<Read>::unit).collect();
        let want = Cause::Kind(Rule::UnitOfNoKindInForce);
        support::say!("enforced: a wrong mod alone is {}; beside a right one in one act {}", said(&alone), said(&together));
        if refused_by(&alone, &want) && refused_by(&together, &want) && !units.contains(&right.unit()) && !units.contains(&wrong.unit()) { Ok(()) } else { Err(Failure::unequal("the wrong mod alone, beside a right one, and the start rows left, neither unit among them", &(&want, &want, [right.unit(), wrong.unit()]), &(alone, together, units))) }
    })
}

#[test]
fn atomic_an_act_refused_for_a_wrong_mod_leaves_no_start_no_fact_and_no_version_of_any_unit_it_asked() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let (right, mixed) = world.starts_listing(rightly(&base, world.attribute)?)?;
        let wrong = listed(&world, unheld(world.attribute)?)?;
        let got = writer.apply(mixed.starting(wrong.clone())).await;
        let asked = [right.unit(), wrong.unit()];
        let starts = start_rows(walls, &writer).await?.iter().filter(|row| asked.contains(&row.unit())).count();
        let facts: Vec<record::fact::FactRow<Read>> = walls.select(&writer, &engine::read::Read::<record::fact::FactRow<Read>>::of()?).await?;
        let versions: Vec<VersionRow<Read>> = walls.select(&writer, &engine::read::Read::<VersionRow<Read>>::of()?).await?;
        let fact_count = facts.iter().filter(|row| asked.contains(&row.unit())).count();
        let version_count = versions.iter().filter(|row| asked.contains(&row.unit())).count();
        support::say!("atomic: the refused act left {starts} starts, {fact_count} facts and {version_count} versions of its two units");
        if refused_by(&got, &Cause::Kind(Rule::UnitOfNoKindInForce)) && starts == 0 && fact_count == 0 && version_count == 0 { Ok(()) } else { Err(Failure::unequal("the act, and the starts, facts and versions it left", &(Rule::UnitOfNoKindInForce, 0_i32, 0_i32, 0_i32), &(got, starts, fact_count, version_count))) }
    })
}

#[test]
fn isolated_a_mod_is_judged_by_its_own_walls_kinds_and_another_wall_holding_none_refuses_the_same_start() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let kindless = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let other = kindless.writer.clone();
        let kindless = kindless.world;
        let (_mine, command) = world.starts_listing(rightly(&base, world.attribute)?)?;
        let mine = writer.apply(command).await;
        let (_theirs, command) = kindless.starts_listing(rightly(&base, kindless.attribute)?)?;
        let theirs = other.apply(command).await;
        let other_units = start_rows(walls, &other).await?.len();
        support::say!("isolated: the modded start in the wall that holds listing is {}; in the wall that holds none {}", said(&mine), said(&theirs));
        if matches!(mine, Ok(Outcome::Applied(_))) && refused_by(&theirs, &Cause::Kind(Rule::UnitOfNoKindInForce)) && other_units == 1 { Ok(()) } else { Err(Failure::unequal("the start in the wall that holds the kind, in the one that holds none, and the start rows of the second", &("Applied", Rule::UnitOfNoKindInForce, 1_i32), &(mine, theirs, other_units))) }
    })
}

#[test]
fn concurrent_twenty_callers_behind_a_barrier_each_get_their_own_outcome_for_a_right_or_a_wrong_mod() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let barrier = Arc::new(tokio::sync::Barrier::new(20));
        let mut tasks = tokio::task::JoinSet::new();
        let mut asked = Vec::new();
        for each in 0..20_usize {
            let right = each % 2 == 0;
            let kind = if right { rightly(&base, world.attribute)? } else { unheld(world.attribute)? };
            let (starting, command) = world.starts_listing(kind)?;
            asked.push((starting.unit(), right));
            let (writer, barrier) = (writer.clone(), Arc::clone(&barrier));
            let _handle = tasks.spawn(async move {
                let _leader = barrier.wait().await;
                (starting.unit(), writer.apply(command).await)
            });
        }
        let mut outcomes = BTreeMap::new();
        while let Some(joined) = tasks.join_next().await {
            let (unit, outcome) = joined?;
            let _before = outcomes.insert(unit, outcome);
        }
        let units: Vec<Uuid> = start_rows(walls, &writer).await?.iter().map(Start::<Read>::unit).collect();
        let want = Cause::Kind(Rule::UnitOfNoKindInForce);
        let mut wrong = Vec::new();
        for (unit, right) in &asked {
            let (own, told) = match outcomes.get(unit) {
                Some(got) => (if matches!(got, Ok(Outcome::Applied(_))) { *right } else { !*right && refused_by(got, &want) }, said(got)),
                None => (false, String::from("no answer")),
            };
            if !own || units.contains(unit) != *right {
                wrong.push(format!("{unit} right {right}: {told}"));
            }
        }
        support::say!("concurrent: 20 callers at once, {} outcomes not their own", wrong.len());
        if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("the outcomes that are not the caller's own", &wrong)) }
    })
}

#[test]
fn audited_a_start_refused_for_its_mod_is_recorded_with_its_code_its_reason_and_the_agent_read_through_its_trigger() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, _base) = founded(&lane, &mut world).await?;
        let (_wrong, command) = world.starts_listing(unheld(world.attribute)?)?;
        let got = writer.apply(command).await;
        let want = Cause::Kind(Rule::UnitOfNoKindInForce);
        let headers: Vec<Header<Cause, Read>> = walls.select(&writer, &engine::read::Read::<Header<Cause, Read>>::of()?).await?;
        let triggers: Vec<trigger::Row<'static, Read>> = walls.select(&writer, &engine::read::Read::<trigger::Row<'static, Read>>::of()?).await?;
        let recorded = headers.iter().find(|header| header.outcome() == transaction::outcome::Outcome::<Cause>::Refused(want.clone())).ok_or_else(|| Failure::missing("the recorded refusal of the act", &(&want, &got)))?;
        let agent = triggers.iter().find(|row| row.id() == recorded.trigger()).map(|row| row.claim().agent());
        support::say!("audited: the refusal is recorded as {} ({}), reason {:?}, agent {agent:?} through its trigger", want.code(), said(&got), recorded.reason());
        if refused_by(&got, &want) && recorded.reason() == "starts a listing" && agent == Some(world.agent) { Ok(()) } else { Err(Failure::unequal("the act, its recorded reason and its agent", &(Rule::UnitOfNoKindInForce, "starts a listing", world.agent), &(&got, recorded.reason(), agent))) }
    })
}

#[test]
fn load_two_hundred_modded_starts_in_one_act_are_timed_beside_two_hundred_plain_ones() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic();
        let (writer, base) = founded(&lane, &mut world).await?;
        let mut timed = Vec::new();
        for modded in [true, false, true, false] {
            let mut command = world.command("starts many listings", Vec::new())?;
            for _each in 0_i32..200_i32 {
                let kind = if modded { rightly(&base, world.attribute)? } else { Starting::of_version(&base)? };
                command = command.starting(listed(&world, kind)?);
            }
            let began = Instant::now();
            ok(writer.apply(command).await, "200 starts in one act")?;
            timed.push((modded, began.elapsed().as_micros()));
        }
        let held = start_rows(walls, &writer).await?.iter().filter(|row| matches!(row.under().modding(), record::start::Modding::Modded(_))).count();
        support::say!("load (the build box, not a cell-limit run): one act of 200 starts, (modded, micros) {timed:?}; {held} modded start rows");
        if held == 400 { Ok(()) } else { Err(Failure::unequal("the modded start rows", &400_i32, &held)) }
    })
}
