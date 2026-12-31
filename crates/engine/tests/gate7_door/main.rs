//! Gate 7, "Generic unit kinds" (docs/design-gates.md): "The writer runs each kind's own checks on every act, through one door, for
//! every unit the act starts or changes." A path changes both its units (design.md 5: "A path lowers one holding and raises another.
//! Each measure sums to zero per act; sides are checked after it"), so a unit an act changes only by a path meets its kind's measures
//! and rules through the same door (`Pin::modding` and `judge::judge`) as a unit whose facts it changes, and a unit pinned to no kind
//! is refused with its code, never skipped. Each check is named by its bar (`immutable_`, `deterministic_`, `ssot_`, `connected_`,
//! `correct_`, `enforced_`, `atomic_`, `isolated_`, `concurrent_`, `audited_`, `compile_proof_`, `load_`); compatibility (bar 12) is
//! N/A before a first release, and mutant and privacy are kept out by the founder's word (2026-11-19: "keep mutation nd privacy. run
//! the 13"), so none of the three has a test. Each good case has its refusal beside it, checked by its cause. A check through the
//! writer runs on a database of its own on the server `DATABASE_URL` names. No assert macro (clippy.toml): each check returns
//! `Result<(), Failure>`.

mod compile;
mod judged;

use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::refusal::Rule;
use engine::recorded::Record;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use record::path::Move;
use record::value::{HoldingRow, Permit, Sides};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use transaction::Header;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};
use fixture::lane::{Lane, connect, found, lane_under};
use fixture::outcome::{is_applied, refused_by, run, said, was_applied};
use fixture::carry::Carrier as _;
use fixture::world::World;
use fixture::standing::modded;

const PURSE: &str = "purse";
const BOX: &str = "box";
/// What a capped purse may hold at most in gold.
const CAP: i64 = 100;
/// What a capped purse holds when a check begins.
const FUNDED: i64 = 90;
/// The refusal of a capped purse's rule: once capped, it holds at most its cap.
const OVER: Cause = Cause::Kind(Rule::Unit(KindRefusal::Operator(OperatorRefusal::MustImply)));
const NOT_ITS_MEASURE: Cause = Cause::Kind(Rule::Unit(KindRefusal::MeasureNotInKind));

/// What the world of the door checks holds beside the fixture's: gold, its own measure, and silver, the one it also measures; the
/// purse and box kinds its project declares.
trait DoorWorld: Sized {

    /// The second measure, silver.
    fn silver(&self) -> Result<Uuid, Failure>;

    /// The purse kind: open, then capped; it holds value in gold, and once capped it holds at most `cap`.
    fn purse(&self, cap: i64) -> Result<Entity, Failure>;

    /// The box kind: it holds value in silver alone, so it declares no gold.
    fn boxed(&self) -> Result<Entity, Failure>;

    /// Version 1 of the purse kind at the cap `CAP`, as the project declares it.
    fn purse_one(&self) -> Result<Version<Entity>, Failure>;

    /// A start of a purse: its kind, its version and its sides, which may owe and hold, are the purse version's.
    fn purse_start(&self) -> Result<Starting, Failure>;

    /// A start of a box: its kind, its version and its sides are the box version's.
    fn box_start(&self) -> Result<Starting, Failure>;

    /// `start` in the first state.
    fn opened(&self, start: Starting) -> Result<Starting, Failure>;

    /// The change of `unit` to capped.
    fn capping(&self, unit: Uuid) -> Result<Changing, Failure>;

    /// The command that pays `minor` in gold from `from` to `to`, changing neither unit's facts.
    fn pays(&self, minor: i64, from: Uuid, to: Uuid) -> Result<Command, Failure>;
}

impl DoorWorld for World {

    fn silver(&self) -> Result<Uuid, Failure> {
        self.also_measured.first().copied().ok_or_else(|| Failure::missing("silver, the second measure of the world,", &self.also_measured))
    }

    fn purse(&self, cap: i64) -> Result<Entity, Failure> {
        let capped = Guard::declared(
            Operand::Fact { holder: Holder::Unit, attribute: self.attribute, fact_type: FactType::Text },
            Operator::Equal,
            Operand::Constant(FactValue::text("capped").map(Value::fact)?),
        )?;
        let within = Guard::declared(Operand::Holding { holder: Holder::Unit, measure: self.measure }, Operator::LessThanOrEqual, Operand::Constant(FactValue::amount(cap).map(Value::fact)?))?;
        let guarded = Guard::declared(Operand::Check(Box::new(capped)), Operator::Implies, Operand::Check(Box::new(within)))?;
        Ok(Entity::new(self.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|kind| kind.then("open", "capped"))
            .map(|kind| kind.valued(Sides::declare(Permit::Allowed, Permit::Allowed)))
            .and_then(|kind| kind.measuring(self.measure))
            .and_then(|kind| kind.ruled(guarded))?)
    }

    fn boxed(&self) -> Result<Entity, Failure> {
        let silver = self.silver()?;
        Ok(Entity::new(self.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
            .map(|kind| kind.valued(Sides::declare(Permit::Allowed, Permit::Allowed)))
            .and_then(|kind| kind.measuring(silver))?)
    }

    fn purse_one(&self) -> Result<Version<Entity>, Failure> {
        Ok(Shelf::<Entity>::of(self.project).declared(PURSE, self.purse(CAP)?)?.1)
    }

    fn purse_start(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.purse_one()?)?)
    }

    fn box_start(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&Shelf::<Entity>::of(self.project).declared(BOX, self.boxed()?)?.1)?)
    }

    fn opened(&self, start: Starting) -> Result<Starting, Failure> {
        Ok(start.stating(FactAsk::new(self.attribute, FactValue::text("open")?, Stance::Assert)))
    }

    fn capping(&self, unit: Uuid) -> Result<Changing, Failure> {
        Ok(Changing::new(unit).stating(FactAsk::new(self.attribute, FactValue::text("capped")?, Stance::Assert)))
    }

    fn pays(&self, minor: i64, from: Uuid, to: Uuid) -> Result<Command, Failure> {
        self.command("pays a purse", vec![path(self.measure, minor, from, to)?])
    }
}

/// A path of `minor` in `measure` from `from` to `to`.
fn path(measure: Uuid, minor: i64, from: Uuid, to: Uuid) -> Result<Move, Failure> {
    Ok(Move::declared(measure, minor, from, to)?)
}

/// A wall founded on `lane`, in a project founded first (a wall of its own whose founding act declares the agent kind and which declares
/// the measures), its state declared at founding and its measures after, version 1 of purse (cap `CAP`) and of box carried in, and a bank
/// purse started that pays every other unit: the writer and the purse version.
async fn founded(lane: &Lane, world: &mut World) -> Result<(Writer, Version<Entity>, Uuid), Failure> {
    let wall = Box::pin(found(lane, world.clone(), &engine::grant::operations().collect::<Vec<_>>())).await?;
    let project = *wall.project.ok_or_else(|| Failure::missing("project whose kinds the wall moves to", &wall.world.wall))?;
    was_applied(&project.writer.apply(project.world.bootstrap()?).await, "the project declares the measures")?;
    *world = wall.world;
    let writer = wall.writer;
    was_applied(&writer.apply(world.bootstrap()?).await, "the measures are declared")?;
    let purse = Shelf::<Entity>::of(world.project).declared(PURSE, world.purse(CAP)?)?.1;
    let boxed = Shelf::<Entity>::of(world.project).declared(BOX, world.boxed()?)?.1;
    was_applied(&writer.apply(world.carrying(&lane.walls, &project, &purse).await?).await, "the wall moves to purse")?;
    was_applied(&writer.apply(world.carrying(&lane.walls, &project, &boxed).await?).await, "the wall moves to box")?;
    let bank = started(&writer, world, world.purse_start()?).await?;
    Ok((writer, purse, bank))
}

/// A unit started under `kind` by its own act: its id.
async fn started(writer: &Writer, world: &World, kind: Starting) -> Result<Uuid, Failure> {
    let starting = world.opened(kind)?;
    was_applied(&writer.apply(world.command("starts a unit", Vec::new())?.starting(starting.clone())).await, "a start")?;
    Ok(starting.unit())
}

/// A purse under `kind`, paid `FUNDED` from `bank` and then capped: its id.
async fn capped(writer: &Writer, world: &World, kind: Starting, bank: Uuid) -> Result<Uuid, Failure> {
    let unit = started(writer, world, kind).await?;
    was_applied(&writer.apply(world.pays(FUNDED, bank, unit)?).await, "the purse is funded")?;
    was_applied(&writer.apply(world.command("caps a purse", Vec::new())?.changing(world.capping(unit)?)).await, "the purse is capped")?;
    Ok(unit)
}

async fn holdings(walls: &Walls, writer: &Writer) -> Result<Vec<HoldingRow<Read>>, Failure> {
    Ok(walls.select::<HoldingRow<Read>>(writer, &engine::read::Read::<HoldingRow<Read>>::of()?).await?)
}

/// The holding rows of `units`, each as its debug text, in the order read.
async fn rows_of(walls: &Walls, writer: &Writer, units: &[Uuid]) -> Result<Vec<String>, Failure> {
    Ok(holdings(walls, writer).await?.iter().filter(|row| units.contains(&row.unit())).map(|row| format!("{row:?}")).collect())
}

// ---- bar 5, correct ----

#[test]
fn correct_a_path_between_two_units_of_kinds_that_declare_its_measure_applies_and_one_from_or_to_a_unit_whose_kind_declares_none_is_refused_jg1251() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = started(&writer, &world, world.purse_start()?).await?;
        let silver_box = started(&writer, &world, world.box_start()?).await?;
        let good = writer.apply(world.pays(5, bank, purse)?).await;
        let from_box = writer.apply(world.pays(5, silver_box, purse)?).await;
        let to_box = writer.apply(world.pays(5, purse, silver_box)?).await;
        let in_silver = writer.apply(world.command("pays a box", vec![path(world.silver()?, 5, silver_box, purse)?])?).await;
        support::say!(
            "correct: gold from a purse to a purse {}; gold from a box, whose kind declares no gold, {}; gold to a box {}; silver from a box to a purse, whose kind declares no silver, {}",
            said(&good),
            said(&from_box),
            said(&to_box),
            said(&in_silver)
        );
        if is_applied(&good) && refused_by(&from_box, &NOT_ITS_MEASURE) && refused_by(&to_box, &NOT_ITS_MEASURE) && refused_by(&in_silver, &NOT_ITS_MEASURE) {
            Ok(())
        } else {
            Err(Failure::unequal("gold to a purse, gold from a box, gold to a box, silver to a purse", &("Applied", NOT_ITS_MEASURE, NOT_ITS_MEASURE, NOT_ITS_MEASURE), &(good, from_box, to_box, in_silver)))
        }
    })
}

#[test]
fn correct_a_unit_changed_only_by_a_path_is_held_to_its_kinds_rule_beside_a_path_the_rule_admits() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let over = writer.apply(world.pays(11, bank, purse)?).await;
        let at_cap = writer.apply(world.pays(10, bank, purse)?).await;
        let past = writer.apply(world.pays(1, bank, purse)?).await;
        let repaid = writer.apply(world.pays(1, purse, bank)?).await;
        support::say!(
            "correct: a capped purse at {FUNDED}, cap {CAP}, changed only by a path: +11 {}; +10 {}; then +1 {}; then -1 {}",
            said(&over),
            said(&at_cap),
            said(&past),
            said(&repaid)
        );
        if refused_by(&over, &OVER) && is_applied(&at_cap) && refused_by(&past, &OVER) && is_applied(&repaid) {
            Ok(())
        } else {
            Err(Failure::unequal("a capped purse paid over its cap, to its cap, past it, and paying back", &(OVER, "Applied", OVER, "Applied"), &(over, at_cap, past, repaid)))
        }
    })
}

#[test]
fn correct_a_modded_unit_changed_only_by_a_path_is_held_to_its_mod_beside_a_unit_of_no_mod() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, base, bank) = founded(&lane, &mut world).await?;
        let tight = capped(&writer, &world, modded(&base, world.purse(95)?)?, bank).await?;
        let plain = capped(&writer, &world, world.purse_start()?, bank).await?;
        let modded_over = writer.apply(world.pays(8, bank, tight)?).await;
        let plain_same = writer.apply(world.pays(8, bank, plain)?).await;
        let modded_within = writer.apply(world.pays(5, bank, tight)?).await;
        support::say!(
            "correct: capped purses at {FUNDED}; one modded to cap 95: +8 {}, +5 {}; one of no mod, cap {CAP}: +8 {}",
            said(&modded_over),
            said(&modded_within),
            said(&plain_same)
        );
        if refused_by(&modded_over, &OVER) && is_applied(&modded_within) && is_applied(&plain_same) {
            Ok(())
        } else {
            Err(Failure::unequal("the modded purse over its cap, the modded one within it, the plain one paid the same", &(OVER, "Applied", "Applied"), &(modded_over, modded_within, plain_same)))
        }
    })
}

// ---- bar 1, immutable ----

#[test]
fn immutable_a_refused_path_leaves_every_holding_row_and_an_applied_one_adds_rows_beside_them() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &lane.walls;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let before = rows_of(walls, &writer, &[bank, purse]).await?;
        let refused = writer.apply(world.pays(20, bank, purse)?).await;
        let after_refusal = rows_of(walls, &writer, &[bank, purse]).await?;
        was_applied(&writer.apply(world.pays(10, bank, purse)?).await, "a path the cap admits")?;
        let after_change = rows_of(walls, &writer, &[bank, purse]).await?;
        let kept = before.iter().all(|row| after_change.contains(row));
        support::say!(
            "immutable: refused {}; holding rows {} before, {} after the refusal (same {}), {} after an applied path (every earlier row kept {kept})",
            said(&refused),
            before.len(),
            after_refusal.len(),
            after_refusal == before,
            after_change.len()
        );
        if refused_by(&refused, &OVER) && after_refusal == before && kept && after_change.len() > before.len() { Ok(()) } else { Err(Failure::unequal("the refused path, then the holding rows after it and after an applied one, which adds to those before", &(OVER, &before, &before), &(refused, after_refusal, after_change))) }
    })
}

// ---- bar 2, deterministic ----

#[test]
fn deterministic_a_replay_of_applied_and_refused_paths_judged_by_their_units_kinds_names_no_difference() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &lane.walls;
        let mut world = World::generic().measuring_more();
        let (writer, base, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let tight = capped(&writer, &world, modded(&base, world.purse(95)?)?, bank).await?;
        let silver_box = started(&writer, &world, world.box_start()?).await?;
        let over = writer.apply(world.pays(20, bank, purse)?).await;
        let modded_over = writer.apply(world.pays(8, bank, tight)?).await;
        let not_gold = writer.apply(world.pays(5, silver_box, purse)?).await;
        was_applied(&writer.apply(world.pays(10, bank, purse)?).await, "a path the cap admits")?;
        let record = Record::read(walls, &writer).await?;
        let other_lane = lane_under(16, Arc::clone(&keys)).await?;
        let other = &other_lane.walls;
        let found = record.check(other).await?;
        support::say!(
            "deterministic: refused {} / {} / {}; the replay of the acts on a second database names {} differences",
            said(&over),
            said(&modded_over),
            said(&not_gold),
            found.len()
        );
        if refused_by(&over, &OVER) && refused_by(&modded_over, &OVER) && refused_by(&not_gold, &NOT_ITS_MEASURE) && found.is_empty() {
            Ok(())
        } else {
            Err(Failure::unequal("the three refused paths and the differences of the replay", &(OVER, OVER, NOT_ITS_MEASURE, "no difference"), &(over, modded_over, not_gold, found)))
        }
    })
}

// ---- bar 3, SSOT ----

#[test]
fn ssot_after_a_restart_the_writer_reads_a_path_units_kind_and_holding_from_the_record_and_judges_it() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let (walls, url) = (&lane.walls, lane.url.clone());
        let mut world = World::generic().measuring_more();
        let (writer, base, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let tight = capped(&writer, &world, modded(&base, world.purse(95)?)?, bank).await?;
        let headers: Vec<Header<Cause, Read>> = walls.select(&writer, &engine::read::Read::<Header<Cause, Read>>::of()?).await?;
        let by = headers.first().cloned().ok_or_else(|| Failure::missing("recorded transaction of the wall", &headers))?;
        let _closed = writer.close().await?;
        let again = connect(&url, 4, Arc::clone(&keys)).await?;
        let restarted = again.open(&by, Clock::System).await?;
        let over = restarted.apply(world.pays(11, bank, purse)?).await;
        let modded_over = restarted.apply(world.pays(6, bank, tight)?).await;
        let within = restarted.apply(world.pays(10, bank, purse)?).await;
        support::say!(
            "ssot: after a restart, memory read from the record: a capped purse +11 {}; the modded one +6 {}; the capped purse +10 {}",
            said(&over),
            said(&modded_over),
            said(&within)
        );
        if refused_by(&over, &OVER) && refused_by(&modded_over, &OVER) && is_applied(&within) { Ok(()) } else { Err(Failure::unequal("after a restart, a capped purse over its cap, the modded one over its cap, the capped one within", &(OVER, OVER, "Applied"), &(over, modded_over, within))) }
    })
}

// ---- bar 4, connected ----

#[test]
fn connected_a_path_naming_a_unit_never_started_is_refused_unit_unknown_beside_one_naming_a_started_unit() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = started(&writer, &world, world.purse_start()?).await?;
        let nowhere = writer.apply(world.pays(5, bank, id::issue())?).await;
        let somewhere = writer.apply(world.pays(5, bank, purse)?).await;
        // A path naming a unit its wall never started is refused for the path itself, PathUnitUnknown (JG511).
        let unknown = Cause::Transaction(transaction::refusal::Refusal::PathUnitUnknown);
        support::say!("connected: a path to a unit never started {}; to a started purse {}", said(&nowhere), said(&somewhere));
        if refused_by(&nowhere, &unknown) && is_applied(&somewhere) { Ok(()) } else { Err(Failure::unequal("a path to a unit never started, and one to a started purse", &(unknown, "Applied"), &(nowhere, somewhere))) }
    })
}

// ---- bar 6, enforced, and bar 7, atomic ----

#[test]
fn enforced_a_path_breaking_its_units_kind_refuses_the_whole_act_beside_a_right_change_and_a_right_path() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let other = started(&writer, &world, world.purse_start()?).await?;
        was_applied(&writer.apply(world.pays(FUNDED, bank, other)?).await, "the second purse is funded")?;
        let alone = writer.apply(world.pays(20, bank, purse)?).await;
        // An act calls one operation: the cap on the second purse is its own act (State), the two paths one act (Move).
        was_applied(&writer.apply(world.command("caps the second purse", Vec::new())?.changing(world.capping(other)?)).await, "the second purse is capped")?;
        let together = writer.apply(world.command("pays two purses", vec![path(world.measure, 5, bank, other)?, path(world.measure, 20, bank, purse)?])?).await;
        let right = writer.apply(world.command("pays two purses", vec![path(world.measure, 5, bank, other)?, path(world.measure, 5, bank, purse)?])?).await;
        support::say!("enforced: a path over the cap alone {}; beside a right change and a right path {}; the same act with the path within the cap {}", said(&alone), said(&together), said(&right));
        if refused_by(&alone, &OVER) && refused_by(&together, &OVER) && is_applied(&right) { Ok(()) } else { Err(Failure::unequal("a path over the cap alone, beside a right path, and the same act within the cap", &(OVER, OVER, "Applied"), &(alone, together, right))) }
    })
}

#[test]
fn atomic_an_act_refused_by_a_path_units_kind_writes_no_holding_row_and_no_fact_of_any_unit_it_asked() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &lane.walls;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let other = started(&writer, &world, world.purse_start()?).await?;
        was_applied(&writer.apply(world.pays(FUNDED, bank, other)?).await, "the second purse is funded")?;
        // An act calls one operation: the cap on the second purse is its own act, before the paths are sent.
        was_applied(&writer.apply(world.command("caps the second purse", Vec::new())?.changing(world.capping(other)?)).await, "the second purse is capped")?;
        let units = [bank, purse, other];
        let facts = engine::read::Read::<record::fact::FactRow<Read>>::of()?;
        let count = |rows: &[record::fact::FactRow<Read>]| rows.iter().filter(|row| units.contains(&row.unit())).count();
        let (holding_before, facts_before) = (rows_of(walls, &writer, &units).await?, count(&walls.select::<record::fact::FactRow<Read>>(&writer, &facts).await?));
        let got = writer.apply(world.command("pays two purses", vec![path(world.measure, 5, bank, other)?, path(world.measure, 20, bank, purse)?])?).await;
        let (holding_after, facts_after) = (rows_of(walls, &writer, &units).await?, count(&walls.select::<record::fact::FactRow<Read>>(&writer, &facts).await?));
        support::say!("atomic: {}; holding rows {} then {}; fact rows {facts_before} then {facts_after}", said(&got), holding_before.len(), holding_after.len());
        if refused_by(&got, &OVER) && holding_before == holding_after && facts_before == facts_after { Ok(()) } else { Err(Failure::unequal("the refused act, then the holding rows and the count of fact rows after it", &(OVER, holding_before, facts_before), &(got, holding_after, facts_after))) }
    })
}

// ---- bar 8, isolated ----

#[test]
fn isolated_a_path_is_judged_by_its_own_walls_kinds_and_names_no_unit_of_another_wall() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let mut other = World::generic().measuring_more();
        let (second, _second_purse, second_bank) = founded(&lane, &mut other).await?;
        let mine = capped(&writer, &world, world.purse_start()?, bank).await?;
        let theirs = started(&second, &other, other.purse_start()?).await?;
        was_applied(&second.apply(other.pays(FUNDED, second_bank, theirs)?).await, "the second wall's purse is funded")?;
        let my_over = writer.apply(world.pays(20, bank, mine)?).await;
        let their_open = second.apply(other.pays(20, second_bank, theirs)?).await;
        let across = writer.apply(world.pays(5, bank, theirs)?).await;
        // A path naming a unit its wall never started is refused for the path itself, PathUnitUnknown (JG511).
        let unknown = Cause::Transaction(transaction::refusal::Refusal::PathUnitUnknown);
        support::say!(
            "isolated: +20 to a capped purse in its wall {}; +20 to an open purse in the second wall {}; a path from the first wall to the second wall's purse {}",
            said(&my_over),
            said(&their_open),
            said(&across)
        );
        if refused_by(&my_over, &OVER) && is_applied(&their_open) && refused_by(&across, &unknown) { Ok(()) } else { Err(Failure::unequal("a capped purse over its cap in its wall, an open one in the second wall, a path across the two", &(OVER, "Applied", unknown), &(my_over, their_open, across))) }
    })
}

// ---- bar 9, concurrent ----

#[test]
fn concurrent_twenty_callers_behind_a_barrier_paying_capped_purses_each_get_their_own_outcome() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &lane.walls;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let mut asked = Vec::new();
        for each in 0..20_usize {
            let over = each % 2 == 0;
            asked.push((capped(&writer, &world, world.purse_start()?, bank).await?, over));
        }
        let barrier = Arc::new(tokio::sync::Barrier::new(20));
        let mut tasks = tokio::task::JoinSet::new();
        for (unit, over) in &asked {
            let minor = if *over { 20 } else { 10 };
            let (writer, barrier, command, unit) = (writer.clone(), Arc::clone(&barrier), world.pays(minor, bank, *unit)?, *unit);
            let _handle = tasks.spawn(async move {
                let _leader = barrier.wait().await;
                (unit, writer.apply(command).await)
            });
        }
        let mut outcomes = BTreeMap::new();
        while let Some(joined) = tasks.join_next().await {
            let (unit, outcome) = joined?;
            let _before = outcomes.insert(unit, outcome);
        }
        let held = holdings(walls, &writer).await?;
        let mut wrong = Vec::new();
        for (unit, over) in &asked {
            let last = held.iter().filter(|row| row.unit() == *unit && row.measure() == world.measure).map(HoldingRow::<Read>::balance).max();
            let (own, told) = match outcomes.get(unit) {
                Some(got) if *over => (refused_by(got, &OVER) && last == Some(FUNDED), said(got)),
                Some(got) => (is_applied(got) && last == Some(CAP), said(got)),
                None => (false, String::from("no answer")),
            };
            if !own {
                wrong.push(format!("{unit} over {over}: {told}, last balance {last:?}"));
            }
        }
        support::say!("concurrent: 20 callers at once, 10 paying past the cap and 10 to it; {} outcomes not their own", wrong.len());
        if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("outcomes not their own", &wrong)) }
    })
}

// ---- bar 10, audited ----

#[test]
fn audited_a_path_refused_by_its_units_kind_is_recorded_with_its_code_its_reason_and_the_agent_read_through_its_trigger() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let walls = &lane.walls;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let purse = capped(&writer, &world, world.purse_start()?, bank).await?;
        let silver_box = started(&writer, &world, world.box_start()?).await?;
        let over = writer.apply(world.pays(20, bank, purse)?).await;
        let not_gold = writer.apply(world.pays(5, silver_box, purse)?).await;
        let headers: Vec<Header<Cause, Read>> = walls.select(&writer, &engine::read::Read::<Header<Cause, Read>>::of()?).await?;
        let triggers: Vec<trigger::Row<'static, Read>> = walls.select(&writer, &engine::read::Read::<trigger::Row<'static, Read>>::of()?).await?;
        let mut seen = Vec::new();
        for want in [OVER, NOT_ITS_MEASURE] {
            let recorded = headers
                .iter()
                .find(|header| header.outcome() == transaction::outcome::Outcome::<Cause>::Refused(want.clone()))
                .ok_or_else(|| Failure::missing("recorded refusal of this cause, the acts being these,", &(&want, &over, &not_gold)))?;
            let agent = triggers.iter().find(|row| row.id() == recorded.trigger()).map(|row| row.claim().agent());
            support::say!("audited: refused {} ({:?}), reason {:?}, agent {agent:?} through its trigger", want.code(), want, recorded.reason());
            seen.push(recorded.reason() == "pays a purse" && agent == Some(world.agent));
        }
        if refused_by(&over, &OVER) && refused_by(&not_gold, &NOT_ITS_MEASURE) && seen == [true, true] { Ok(()) } else { Err(Failure::unequal("the two refused paths, and whether each is recorded with its reason and its agent", &(OVER, NOT_ITS_MEASURE, [true, true]), &(over, not_gold, seen))) }
    })
}

// ---- bar 14, load (the build box, not a cell-limit run) ----

#[test]
fn load_one_act_of_two_hundred_paths_whose_units_meet_their_kinds_through_the_door_is_timed() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let lane = lane_under(16, Arc::clone(&keys)).await?;
        let mut world = World::generic().measuring_more();
        let (writer, _purse, bank) = founded(&lane, &mut world).await?;
        let mut starting = world.command("starts many purses", Vec::new())?;
        let mut units = Vec::new();
        for _each in 0_i32..200_i32 {
            let start = world.opened(world.purse_start()?)?;
            units.push(start.unit());
            starting = starting.starting(start);
        }
        was_applied(&writer.apply(starting).await, "200 starts")?;
        let mut timed = Vec::new();
        for round in 0..3_i64 {
            let mut paths = Vec::new();
            for unit in &units {
                paths.push(path(world.measure, 1, bank, *unit)?);
            }
            let began = Instant::now();
            was_applied(&writer.apply(world.command("pays many purses", paths)?).await, "200 paths in one act")?;
            timed.push((round, began.elapsed().as_micros()));
        }
        support::say!("load (the build box, not a cell-limit run): one act of 200 paths from one purse to 200, each unit judged by its kind, (round, micros) {timed:?}");
        if timed.len() == 3 { Ok(()) } else { Err(Failure::unequal("the rounds timed", &3_i32, &timed)) }
    })
}

