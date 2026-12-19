//! A modded unit's later acts, through the writer (founder-rulings.md, 2026-11-19, "do A", answering "where a unit's mod of its kind
//! is recorded"; design.md, Mods: "A unit's mod may add, tighten or loosen while the promises hold"): every act after the start is
//! judged by the kind as the unit's own mod modifies it, the mod read by the writer's memory from the unit's start row, its one
//! home. Each check runs on a database of its own on the server `DATABASE_URL` names, is named by its bar and returns
//! `Result<(), String>`, no assert macro (clippy.toml).

use unit::records::Stateful;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::refusal::Rule;
use engine::recorded::Record;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use record::start::Start;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use transaction::Header;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};

use fixture::lane::{Lane, connect, found, lane_under};
use fixture::outcome::{is_applied, refused_by, run, said, shown, was_applied};
use fixture::carry::Carrier as _;
use fixture::sealed::Sealed;
use fixture::world::World;
use fixture::lane::{start_rows, versions_of};
use fixture::standing::modded;

const KIND: &str = "listing";
const STEP: Cause = Cause::Kind(Rule::StateStepNotAllowed);

/// What the world of the later-act checks holds beside the fixture's: its units state their state by the world's attribute, and one
/// attribute more, `extra`, which a mod adds.
trait LaterWorld: Sized {

    /// The attribute a mod adds to the listing kind.
    fn extra(&self) -> Result<Uuid, String>;

    /// The command that declares `attribute`, a text.
    fn declares(&self, attribute: Uuid) -> Result<DeclaringCommand, String>;

    /// A start of a "listing" unit under `kind`, in its first state, with no command of its own.
    fn listed(&self, start: Starting) -> Result<Starting, String>;

    /// The change of `unit` to the state `to`.
    fn moving(&self, unit: Uuid, to: &str) -> Result<Changing, String>;

    /// The command that moves `unit` to the state `to`.
    fn moves(&self, unit: Uuid, to: &str) -> Result<Command, String>;

    /// The listing kind: open, then sold or held.
    fn listing(&self) -> Result<Entity, String>;

    /// The body of the mod that drops the step to held: it allows less.
    fn no_hold(&self) -> Result<Entity, String>;

    /// The body of the mod that adds the state closed, reached from sold.
    fn closing(&self) -> Result<Entity, String>;

    /// The body of the mod that adds the attribute `extra`.
    fn noting(&self) -> Result<Entity, String>;
}

impl LaterWorld for World {

    fn extra(&self) -> Result<Uuid, String> {
        self.also_stated.first().copied().ok_or_else(|| String::from("the world states no extra attribute"))
    }

    fn declares(&self, attribute: Uuid) -> Result<DeclaringCommand, String> {
        let fact = FactDeclaration::parse(&attribute.to_string(), &Self::any_text()).map_err(shown)?;
        Ok(self.declaring("declares an attribute")?.declaring(Declare::Fact(fact)))
    }

    fn listed(&self, start: Starting) -> Result<Starting, String> {
        Ok(start.stating(FactAsk::new(self.attribute, FactValue::text("open").map_err(shown)?, Stance::Assert)))
    }

    fn moving(&self, unit: Uuid, to: &str) -> Result<Changing, String> {
        Ok(Changing::new(unit).stating(FactAsk::new(self.attribute, FactValue::text(to).map_err(shown)?, Stance::Assert)))
    }

    fn moves(&self, unit: Uuid, to: &str) -> Result<Command, String> {
        Ok(self.command("moves a listing", Vec::new())?.changing(self.moving(unit, to)?))
    }

    fn listing(&self) -> Result<Entity, String> {
        self.no_hold()?.then("open", "held").map_err(shown)
    }

    fn no_hold(&self) -> Result<Entity, String> {
        Entity::new(self.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|kind| kind.then("open", "sold")).map_err(shown)
    }

    fn closing(&self) -> Result<Entity, String> {
        self.listing()?.then("sold", "closed").map_err(shown)
    }

    fn noting(&self) -> Result<Entity, String> {
        self.listing()?.with(self.extra()?, Sensitivity::NotSensitive).map_err(shown)
    }
}

fn plain(base: &Version<Entity>) -> Result<Starting, String> {
    Starting::of_version(base).map_err(shown)
}

/// A wall founded on `lane`, in a project founded first, its state and extra attributes declared and version 1 of "listing" carried
/// in.
async fn founded_with_extra(lane: &Lane, world: &mut World) -> Result<(Writer, Version<Entity>), String> {
    let wall = found(lane, world.clone(), &engine::grant::operations().collect::<Vec<_>>()).await?;
    let project = *wall.project.ok_or_else(|| String::from("the wall moves to no project's kinds"))?;
    let defines = wall.defines.ok_or_else(|| String::from("the wall moves to no project's kinds"))?;
    *world = wall.world;
    was_applied(&project.writer.apply(project.world.declares(world.extra()?)?).await, "the project declares the extra attribute")?;
    was_applied(&wall.writer.apply(world.declares(world.extra()?)?).await, "the extra attribute is declared")?;
    let version = Shelf::<Entity>::of(world.project).declared(KIND, world.listing()?).map_err(shown)?.1;
    let mut command = project.world.command("declares a kind version", Vec::new())?;
    for fact in defines.defines(&version,&project.world.standing_declarations()?).map_err(shown)?.facts().map_err(shown)? {
        command = command.action_stating(fact);
    }
    let sealed = Sealed::new();
    sealed.declared(&lane.walls, &project.writer, command, &version, "the project declares a kind version").await?;
    was_applied(&wall.writer.apply(world.carries(&version, sealed.of(&version)?)?).await, "the wall moves to listing")?;
    Ok((wall.writer, version))
}

/// A unit started under `kind` by its own act: its id.
async fn started(writer: &Writer, world: &World, start: Starting) -> Result<Uuid, String> {
    let starting = world.listed(start)?;
    was_applied(&writer.apply(world.command("starts a listing", Vec::new())?.starting(starting.clone())).await, "a start")?;
    Ok(starting.unit())
}

// ---- bar 5, correct ----

#[test]
fn correct_a_later_step_a_units_mod_drops_is_refused_by_the_writer_beside_the_unit_of_no_mod_and_a_step_the_mod_keeps() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let held = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let sold = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        let dropped = writer.apply(world.moves(held, "held")?).await;
        let kept = writer.apply(world.moves(sold, "sold")?).await;
        let plain_held = writer.apply(world.moves(plain_unit, "held")?).await;
        println!("correct: a modded unit to held, which its mod drops: {}; one to sold: {}; a unit of no mod to held: {}", said(&dropped), said(&kept), said(&plain_held));
        if refused_by(&dropped, STEP) && is_applied(&kept) && is_applied(&plain_held) { Ok(()) } else { Err(format!("{}; {}; {}", said(&dropped), said(&kept), said(&plain_held))) }
    })
}

#[test]
fn correct_a_later_step_a_units_mod_adds_is_applied_by_the_writer_beside_the_unit_of_no_mod_refused_it() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.closing()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        was_applied(&writer.apply(world.moves(modded_unit, "sold")?).await, "the modded unit is sold")?;
        was_applied(&writer.apply(world.moves(plain_unit, "sold")?).await, "the unit of no mod is sold")?;
        let added = writer.apply(world.moves(modded_unit, "closed")?).await;
        let plain_closed = writer.apply(world.moves(plain_unit, "closed")?).await;
        println!("correct: a modded unit sold to closed, which its mod adds: {}; a unit of no mod: {}", said(&added), said(&plain_closed));
        if is_applied(&added) && refused_by(&plain_closed, STEP) { Ok(()) } else { Err(format!("{}; {}", said(&added), said(&plain_closed))) }
    })
}

#[test]
fn correct_a_later_fact_of_an_attribute_a_units_mod_adds_is_applied_by_the_writer_beside_the_unit_of_no_mod_refused() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.noting()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        let noting = |unit: Uuid| -> Result<Command, String> {
            Ok(world.command("notes a listing", Vec::new())?.changing(Changing::new(unit).stating(FactAsk::new(world.extra()?, FactValue::text("extra").map_err(shown)?, Stance::Assert))))
        };
        let added = writer.apply(noting(modded_unit)?).await;
        let plain_noted = writer.apply(noting(plain_unit)?).await;
        let want = Cause::Kind(Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        println!("correct: a later fact the mod adds, on the modded unit: {}; on a unit of no mod: {}", said(&added), said(&plain_noted));
        if is_applied(&added) && refused_by(&plain_noted, want) { Ok(()) } else { Err(format!("{}; {}", said(&added), said(&plain_noted))) }
    })
}

// ---- bar 1, immutable ----

#[test]
fn immutable_a_later_act_refused_by_a_units_mod_leaves_its_start_row_and_its_one_version_and_one_applied_makes_version_two() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let row = |rows: Vec<Start<Read>>| rows.iter().filter(|row| row.unit() == unit).map(|row| format!("{row:?}")).collect::<Vec<String>>();
        let before = row(start_rows(walls, &writer).await?);
        let refused = writer.apply(world.moves(unit, "held")?).await;
        let after_refusal = (row(start_rows(walls, &writer).await?), versions_of(walls, &writer, unit).await?);
        was_applied(&writer.apply(world.moves(unit, "sold")?).await, "the step the mod keeps")?;
        let after_change = (row(start_rows(walls, &writer).await?), versions_of(walls, &writer, unit).await?);
        println!(
            "immutable: refused {}; then start row same {} and versions {:?}; after the applied step, start row same {} and versions {:?}",
            said(&refused),
            after_refusal.0 == before,
            after_refusal.1,
            after_change.0 == before,
            after_change.1
        );
        if refused_by(&refused, STEP) && before.len() == 1 && after_refusal == (before.clone(), vec![1]) && after_change == (before, vec![1, 2]) { Ok(()) } else { Err(format!("{after_refusal:?} {after_change:?}")) }
    })
}

// ---- bar 2, deterministic ----

#[test]
fn deterministic_a_replay_of_a_modded_units_applied_and_refused_later_acts_names_no_difference() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let unit = started(&writer, &world, modded(&base, world.closing()?)?).await?;
        was_applied(&writer.apply(world.moves(unit, "sold")?).await, "sold")?;
        let refused = writer.apply(world.moves(unit, "held")?).await;
        was_applied(&writer.apply(world.moves(unit, "closed")?).await, "closed, the step the mod adds")?;
        let record = Record::read(walls, &writer).await.map_err(shown)?;
        let other = lane_under(16, Arc::clone(&keys)).await?;
        let found = record.check(&other.walls).await.map_err(shown)?;
        println!("deterministic: sold to held, which no body names, is {}; the replay of the acts on a second database names {} differences", said(&refused), found.len());
        if refused_by(&refused, STEP) && found.is_empty() { Ok(()) } else { Err(format!("held {}; differences {found:?}", said(&refused))) }
    })
}

// ---- bar 3, SSOT ----

#[test]
fn ssot_after_a_restart_the_writer_reads_a_units_mod_from_its_start_row_alone_and_judges_its_later_acts_by_it() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let (walls, url) = (&*lane.walls, lane.url.clone());
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let tight = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let added = started(&writer, &world, modded(&base, world.closing()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        was_applied(&writer.apply(world.moves(added, "sold")?).await, "sold before the restart")?;
        let headers: Vec<Header<Cause, Read>> = walls.select(&writer, &engine::read::Read::<Header<Cause, Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let by = headers.first().cloned().ok_or_else(|| String::from("no transaction"))?;
        let _closed = writer.close().await.map_err(shown)?;
        let again = connect(&url, 4, Arc::clone(&keys)).await?;
        let restarted = again.open(&by, Clock::System).await.map_err(shown)?;
        let dropped = restarted.apply(world.moves(tight, "held")?).await;
        let closed = restarted.apply(world.moves(added, "closed")?).await;
        let plain_held = restarted.apply(world.moves(plain_unit, "held")?).await;
        println!(
            "ssot: after a restart, memory read from the record: the tightened unit to held {}; the closing unit to closed {}; a unit of no mod to held {}",
            said(&dropped),
            said(&closed),
            said(&plain_held)
        );
        if refused_by(&dropped, STEP) && is_applied(&closed) && is_applied(&plain_held) { Ok(()) } else { Err(format!("{}; {}; {}", said(&dropped), said(&closed), said(&plain_held))) }
    })
}

// ---- bar 4, connected ----

#[test]
fn connected_each_unit_an_act_changes_is_judged_by_its_own_kind_property_so_a_mod_reaches_no_other_unit() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        let other_plain = started(&writer, &world, plain(&base)?).await?;
        let good = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(plain_unit, "held")?).changing(world.moving(modded_unit, "sold")?)).await;
        let bad = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(other_plain, "sold")?).changing(world.moving(modded_unit, "held")?)).await;
        println!("connected: one act moving a unit of no mod to held and the modded unit to sold: {}; one moving the modded unit to held: {}", said(&good), said(&bad));
        if is_applied(&good) && refused_by(&bad, STEP) { Ok(()) } else { Err(format!("{}; {}", said(&good), said(&bad))) }
    })
}

// ---- bar 6, enforced, and bar 7, atomic ----

#[test]
fn enforced_a_later_act_a_units_mod_refuses_is_refused_by_the_writer_alone_and_beside_a_right_change_which_then_applies_neither() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        let alone = writer.apply(world.moves(modded_unit, "held")?).await;
        let together = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(plain_unit, "sold")?).changing(world.moving(modded_unit, "held")?)).await;
        let (modded_versions, plain_versions) = (versions_of(walls, &writer, modded_unit).await?, versions_of(walls, &writer, plain_unit).await?);
        println!("enforced: alone {}; beside a right change {}; versions after: modded {modded_versions:?}, no mod {plain_versions:?}", said(&alone), said(&together));
        if refused_by(&alone, STEP) && refused_by(&together, STEP) && modded_versions == [1] && plain_versions == [1] {
            Ok(())
        } else {
            Err(format!("{} {} {modded_versions:?} {plain_versions:?}", said(&alone), said(&together)))
        }
    })
}

#[test]
fn atomic_a_later_act_refused_by_a_units_mod_writes_no_fact_and_no_version_of_any_unit_it_asked() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let plain_unit = started(&writer, &world, plain(&base)?).await?;
        let count = |rows: &[record::fact::FactRow<Read>]| rows.iter().filter(|row| [modded_unit, plain_unit].contains(&row.unit())).count();
        let read = engine::read::Read::<record::fact::FactRow<Read>>::of().map_err(shown)?;
        let before = count(&walls.select::<record::fact::FactRow<Read>>(&writer, &read).await.map_err(shown)?);
        let got = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(plain_unit, "sold")?).changing(world.moving(modded_unit, "held")?)).await;
        let after = count(&walls.select::<record::fact::FactRow<Read>>(&writer, &read).await.map_err(shown)?);
        let versions = (versions_of(walls, &writer, modded_unit).await?, versions_of(walls, &writer, plain_unit).await?);
        println!("atomic: {}; the two units' fact rows {before} before and {after} after; versions {versions:?}", said(&got));
        if refused_by(&got, STEP) && before == after && versions == (vec![1], vec![1]) { Ok(()) } else { Err(format!("{}: facts {before} then {after}, versions {versions:?}", said(&got))) }
    })
}

// ---- bar 8, isolated ----

#[test]
fn isolated_a_units_mod_in_one_wall_reaches_no_unit_of_another_wall_on_the_same_engine() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let mut other = World::generic().stating_more();
        let (second, _second_base) = founded_with_extra(&lane, &mut other).await?;
        let modded_unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let theirs = started(&second, &other, plain(&base)?).await?;
        let mine = writer.apply(world.moves(modded_unit, "held")?).await;
        let their_step = second.apply(other.moves(theirs, "held")?).await;
        let modded_rows = start_rows(walls, &second).await?.iter().filter(|row| matches!(row.under().modding(), record::start::Modding::Modded(_))).count();
        println!(
            "isolated: the modded unit's step to held in its wall {}; the same step of a unit of no mod in the second wall {}; modded start rows in the second wall {modded_rows}",
            said(&mine),
            said(&their_step)
        );
        if refused_by(&mine, STEP) && is_applied(&their_step) && modded_rows == 0 { Ok(()) } else { Err(format!("{}; {}; {modded_rows}", said(&mine), said(&their_step))) }
    })
}

// ---- bar 9, concurrent ----

#[test]
fn concurrent_twenty_callers_behind_a_barrier_moving_modded_and_plain_units_to_held_each_get_their_own_outcome() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let mut asked = Vec::new();
        for each in 0..20_usize {
            let is_modded = each % 2 == 0;
            let kind = if is_modded { modded(&base, world.no_hold()?)? } else { plain(&base)? };
            asked.push((started(&writer, &world, kind).await?, is_modded));
        }
        let barrier = Arc::new(tokio::sync::Barrier::new(20));
        let mut tasks = tokio::task::JoinSet::new();
        for (unit, _is_modded) in &asked {
            let (writer, barrier, command, unit) = (writer.clone(), Arc::clone(&barrier), world.moves(*unit, "held")?, *unit);
            let _handle = tasks.spawn(async move {
                let _leader = barrier.wait().await;
                (unit, writer.apply(command).await)
            });
        }
        let mut outcomes = BTreeMap::new();
        while let Some(joined) = tasks.join_next().await {
            let (unit, outcome) = joined.map_err(shown)?;
            let _before = outcomes.insert(unit, outcome);
        }
        let mut wrong = Vec::new();
        for (unit, is_modded) in &asked {
            let versions = versions_of(walls, &writer, *unit).await?;
            let (own, told) = match outcomes.get(unit) {
                Some(got) if *is_modded => (refused_by(got, STEP) && versions == [1], said(got)),
                Some(got) => (is_applied(got) && versions == [1, 2], said(got)),
                None => (false, String::from("no answer")),
            };
            if !own {
                wrong.push(format!("{unit} modded {is_modded}: {told}, versions {versions:?}"));
            }
        }
        println!("concurrent: 20 callers at once, 10 modded units to held and 10 of no mod; {} outcomes not their own", wrong.len());
        if wrong.is_empty() { Ok(()) } else { Err(format!("outcomes not their own: {wrong:?}")) }
    })
}

// ---- bar 10, audited ----

#[test]
fn audited_a_later_act_refused_by_a_units_mod_is_recorded_with_its_code_its_reason_and_the_agent_read_through_its_trigger() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let unit = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let got = writer.apply(world.moves(unit, "held")?).await;
        let headers: Vec<Header<Cause, Read>> = walls.select(&writer, &engine::read::Read::<Header<Cause, Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let triggers: Vec<trigger::Row<'static, Read>> = walls.select(&writer, &engine::read::Read::<trigger::Row<'static, Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let recorded = headers
            .iter()
            .find(|header| header.outcome() == transaction::outcome::Outcome::<Cause>::Refused(STEP))
            .ok_or_else(|| format!("no recorded refusal {STEP:?}; the act was {}", said(&got)))?;
        let agent = triggers.iter().find(|row| row.id() == recorded.trigger()).map(|row| row.claim().agent());
        println!("audited: the refusal is recorded as {} ({}), reason {:?}, agent {agent:?} through its trigger", STEP.code(), said(&got), recorded.reason());
        if refused_by(&got, STEP) && recorded.reason() == "moves a listing" && agent == Some(world.agent) { Ok(()) } else { Err(format!("reason {:?}, agent {agent:?}, want {}", recorded.reason(), world.agent)) }
    })
}

// ---- bar 14, load (the build box, not a cell-limit run) ----

#[test]
fn load_two_hundred_later_changes_of_modded_units_in_one_act_are_timed_beside_two_hundred_of_units_of_no_mod() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let mut timed = Vec::new();
        for is_modded in [true, false, true, false] {
            let mut starting = world.command("starts many listings", Vec::new())?;
            let mut units = Vec::new();
            for _each in 0..200 {
                let start = world.listed(if is_modded { modded(&base, world.no_hold()?)? } else { plain(&base)? })?;
                units.push(start.unit());
                starting = starting.starting(start);
            }
            was_applied(&writer.apply(starting).await, "200 starts")?;
            let mut changing = world.command("sells many listings", Vec::new())?;
            for unit in &units {
                changing = changing.changing(world.moving(*unit, "sold")?);
            }
            let began = Instant::now();
            was_applied(&writer.apply(changing).await, "200 later changes in one act")?;
            timed.push((is_modded, began.elapsed().as_micros()));
        }
        println!("load (the build box, not a cell-limit run): one act of 200 later changes, (modded, micros) {timed:?}");
        if timed.len() == 4 { Ok(()) } else { Err(format!("{timed:?}")) }
    })
}

/// The connected check above passes on code that reads no mod (box record mh-5): its second act moves a unit already sold, which no
/// body lets reach held. Here the second act moves a second modded unit still open, so only its mod refuses the step.
#[test]
fn connected_b_an_act_moving_a_unit_of_no_mod_and_a_modded_unit_still_open_to_held_is_refused_by_the_modded_units_own_kind_property() -> Result<(), String> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &*lane.walls;
        let mut world = World::generic().stating_more();
        let (writer, base) = founded_with_extra(&lane, &mut world).await?;
        let first_modded = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let second_modded = started(&writer, &world, modded(&base, world.no_hold()?)?).await?;
        let first_plain = started(&writer, &world, plain(&base)?).await?;
        let second_plain = started(&writer, &world, plain(&base)?).await?;
        let good = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(first_plain, "held")?).changing(world.moving(first_modded, "sold")?)).await;
        let bad = writer.apply(world.command("moves two listings", Vec::new())?.changing(world.moving(second_plain, "held")?).changing(world.moving(second_modded, "held")?)).await;
        let versions = (versions_of(walls, &writer, second_plain).await?, versions_of(walls, &writer, second_modded).await?);
        println!(
            "connected_b: a unit of no mod to held beside a modded one to sold: {}; a unit of no mod to held beside a modded one still open to held: {}; their versions {versions:?}",
            said(&good),
            said(&bad)
        );
        if is_applied(&good) && refused_by(&bad, STEP) && versions == (vec![1], vec![1]) { Ok(()) } else { Err(format!("{}; {}; {versions:?}", said(&good), said(&bad))) }
    })
}

