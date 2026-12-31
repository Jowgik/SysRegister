//! Point (c) through the writer: a wall's move to a new version of a kind is refused while a unit, modded or not, stands in a state the
//! version drops, and applied when none does; each check runs on a database of its own on the server `DATABASE_URL` names and is named
//! by its bar. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

use crate::{KIND, no_hold, without_sold};
use support::failure::Failure;
use support::project::{World, declares_version, engine_on, project_of, run};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, Founding, Starting};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::refusal::Rule;
use engine::recorded::Record;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use transaction::Header;
use unit::access::Access;
use unit::mods::Mod;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::world::{AGENT};
use fixture::lane::{start_rows, versions_of};
use fixture::outcome::{is_applied, refused_by, said, was_applied};

const MOVE: Cause = Cause::Kind(Rule::MoveBreaksUnit);
const STEP: Cause = Cause::Kind(Rule::StateStepNotAllowed);

/// The two versions of "listing" a project declares, 2 dropping the state sold.
fn versions(world: &World) -> Result<(Version<Entity>, Version<Entity>), Failure> {
    let (shelf, first) = Shelf::<Entity>::of(world.project).declared(KIND, crate::listing(world.state)?)?;
    let (_shelf, second) = shelf.declared(KIND, without_sold(world.state)?)?;
    Ok((first, second))
}

/// A wall founded on `walls` with its state declared and version 1 of "listing" carried in: the writer, versions 1 and 2.
async fn founded(walls: &Walls, world: &mut World) -> Result<(Writer, Version<Entity>, Version<Entity>), Failure> {
    let (pwriter, project, agent_declared) = project_of(walls, world, &[]).await?;
    let foundation = walls.foundation(Clock::System).await?;
    world.wall = foundation.wall();
    let agent_kind = Shelf::<unit::agent::Agent>::of(world.project).declared(AGENT, unit::agent::Agent::new(world.state, "active", Sensitivity::NotSensitive, Access::Open)?)?.1;
    let first = Starting::of_version(&agent_kind)?;
    world.agent = first.unit();
    let mut founding = Founding::new(world.signer()?, String::from("founds the wall"), first, &Carried::moved(world.project, &agent_kind, agent_declared, [&world.state_declared()?])?)?.declaring(world.state_declared()?);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let (writer, outcome) = Box::pin(walls.found(foundation, world.origin_key()?.public(), Command::try_from(founding)?)).await?;
    was_applied(&Ok(outcome), "the founding act")?;
    let (first_version, second_version) = versions(world)?;
    for version in [&first_version, &second_version] {
        let declaring = declares_version(walls, &pwriter, &project, version).await?;
        let _replaced = world.sealed.lock()?.insert((version.name().to_owned(), version.version()), declaring);
    }
    was_applied(&writer.apply(world.carries(&first_version)?).await, "the wall moves to listing")?;
    Ok((writer, first_version, second_version))
}

/// The mod of version 1 a unit holds that is tightened (no step to held): the start of that unit is made from it (`Starting::of_mod`).
fn modded(world: &World, base: &Version<Entity>) -> Result<Mod<Entity>, Failure> {
    Ok(Mod::of(base, no_hold(world.state)?)?)
}

/// A unit started under `kind` in open by its own act, then moved to `to` when it is not open: its id.
async fn started_in(writer: &Writer, world: &World, starting: Starting, to: &str) -> Result<Uuid, Failure> {
    was_applied(&writer.apply(world.command("starts a listing")?.starting(starting.clone())).await, "a start")?;
    if to != "open" {
        was_applied(&writer.apply(world.moves(starting.unit(), to)?).await, "a move of the unit")?;
    }
    Ok(starting.unit())
}

/// A wall with a modded unit and a plain one in sold, and the move to version 2 refused for them.
struct Stuck {
    writer: Writer,
    world: World,
    base: Version<Entity>,
    second: Version<Entity>,
    modded_unit: Uuid,
    plain_unit: Uuid,
}

async fn stuck(walls: &Walls) -> Result<Stuck, Failure> {
    let mut world = World::new();
    let (writer, base, second) = founded(walls, &mut world).await?;
    let modded_unit = started_in(&writer, &world, world.listed_modded(&modded(&world, &base)?)?, "sold").await?;
    let plain_unit = started_in(&writer, &world, world.listed(&base)?, "sold").await?;
    Ok(Stuck { writer, world, base, second, modded_unit, plain_unit })
}

#[test]
fn correct_c_the_writer_refuses_a_move_while_a_modded_unit_and_a_plain_one_stand_in_the_state_it_drops_and_applies_it_when_none_does() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let refused = held.writer.apply(held.world.carries(&held.second)?).await;
        let mut other_world = World::new();
        let (other, first, other_second) = founded(&walls, &mut other_world).await?;
        let _open = started_in(&other, &other_world, other_world.listed_modded(&modded(&other_world, &first)?)?, "open").await?;
        let moved = other.apply(other_world.carries(&other_second)?).await;
        support::say!("correct_c: the move beside a modded and a plain unit in sold: {}; the move beside a modded unit in open: {}", said(&refused), said(&moved));
        if refused_by(&refused, &MOVE) && is_applied(&moved) { Ok(()) } else { Err(Failure::unequal("the move beside two units in sold, and the move beside none", &(MOVE, "Applied"), &(&refused, &moved))) }
    })
}

#[test]
fn enforced_c_a_refused_move_leaves_version_1_in_force_so_a_start_under_version_2_is_refused_and_one_under_version_1_applies() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let refused = held.writer.apply(held.world.carries(&held.second)?).await;
        let under_two = held.writer.apply(held.world.command("starts a listing")?.starting(held.world.listed(&held.second)?)).await;
        let under_one = held.writer.apply(held.world.command("starts a listing")?.starting(held.world.listed(&held.base)?)).await;
        support::say!("enforced_c: the move {}; a start under version 2: {}; under version 1: {}", said(&refused), said(&under_two), said(&under_one));
        if refused_by(&refused, &MOVE) && refused_by(&under_two, &Cause::Kind(Rule::UnitOfNoKindInForce)) && is_applied(&under_one) { Ok(()) } else { Err(Failure::unequal("the move, a start under version 2 and a start under version 1", &(MOVE, Cause::Kind(Rule::UnitOfNoKindInForce), "Applied"), &(&refused, &under_two, &under_one))) }
    })
}

#[test]
fn atomic_c_a_refused_move_writes_no_version_of_any_unit_and_changes_no_start_row() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let before = (versions_of(&walls, &held.writer, held.modded_unit).await?, versions_of(&walls, &held.writer, held.plain_unit).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        let refused = held.writer.apply(held.world.carries(&held.second)?).await;
        let after = (versions_of(&walls, &held.writer, held.modded_unit).await?, versions_of(&walls, &held.writer, held.plain_unit).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        support::say!("atomic_c: the move {}; unit versions before {:?} {:?}, after {:?} {:?}; start rows equal: {}", said(&refused), before.0, before.1, after.0, after.1, before.2 == after.2);
        if refused_by(&refused, &MOVE) && before == after && before.0 == [1, 2] && before.1 == [1, 2] { Ok(()) } else { Err(Failure::unequal("the refused move, and the versions 1 and 2 of each unit and the start rows after it", &(MOVE, &before), &(&refused, &after))) }
    })
}

#[test]
fn isolated_c_a_wall_the_move_is_refused_in_does_not_stop_another_wall_of_the_same_engine_moving_to_the_same_version() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let mut free_world = World::new();
        let (free, _first, free_second) = founded(&walls, &mut free_world).await?;
        let refused = held.writer.apply(held.world.carries(&held.second)?).await;
        let moved = free.apply(free_world.carries(&free_second)?).await;
        let again = held.writer.apply(held.world.carries(&held.second)?).await;
        support::say!("isolated_c: wall one {}; wall two {}; wall one again {}", said(&refused), said(&moved), said(&again));
        if refused_by(&refused, &MOVE) && is_applied(&moved) && refused_by(&again, &MOVE) { Ok(()) } else { Err(Failure::unequal("the move of wall one, of wall two, and of wall one again", &(MOVE, "Applied", MOVE), &(&refused, &moved, &again))) }
    })
}

#[test]
fn audited_c_a_refused_move_is_recorded_with_its_code_its_reason_and_the_agent_read_through_its_trigger() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let got = held.writer.apply(held.world.carries(&held.second)?).await;
        let headers: Vec<Header<Cause, Read>> = walls.select(&held.writer, &engine::read::Read::<Header<Cause, Read>>::of()?).await?;
        let triggers: Vec<trigger::Row<'static, Read>> = walls.select(&held.writer, &engine::read::Read::<trigger::Row<'static, Read>>::of()?).await?;
        let recorded = headers.iter().find(|header| header.outcome() == transaction::outcome::Outcome::<Cause>::Refused(MOVE)).ok_or_else(|| Failure::missing("recorded refusal of this cause", &(MOVE, &got, &headers)))?;
        let agent = triggers.iter().find(|row| row.id() == recorded.trigger()).map(|row| row.claim().agent());
        support::say!("audited_c: the refusal is recorded as {} ({}), reason {:?}, agent {agent:?} through its trigger", MOVE.code(), said(&got), recorded.reason());
        if refused_by(&got, &MOVE) && recorded.reason() == "carries a kind version" && agent == Some(held.world.agent) { Ok(()) } else { Err(Failure::unequal("the refused move, its recorded reason and its agent", &(MOVE, "carries a kind version", Some(held.world.agent)), &(&got, recorded.reason(), agent))) }
    })
}

#[test]
fn deterministic_c_a_replay_of_the_record_with_a_refused_move_names_no_difference() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let refused = held.writer.apply(held.world.carries(&held.second)?).await;
        let record = Record::read(&walls, &held.writer).await?;
        let found = record.check(&engine_on(&keys).await?).await?;
        support::say!("deterministic_c: the move {}; the replay of the record on a second database names {} differences", said(&refused), found.len());
        if refused_by(&refused, &MOVE) && found.is_empty() { Ok(()) } else { Err(Failure::unequal("the refused move, and the differences its replay names", &(MOVE, "none"), &(&refused, &found))) }
    })
}

#[test]
fn immutable_c_a_move_to_version_2_leaves_a_modded_units_start_row_alone_and_the_unit_is_still_held_by_its_mod() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let mut world = World::new();
        let (writer, base, second) = founded(&walls, &mut world).await?;
        let unit = started_in(&writer, &world, world.listed_modded(&modded(&world, &base)?)?, "open").await?;
        let before: Vec<String> = start_rows(&walls, &writer).await?.iter().filter(|row| row.unit() == unit).map(|row| format!("{row:?}")).collect();
        let moved = writer.apply(world.carries(&second)?).await;
        let after: Vec<String> = start_rows(&walls, &writer).await?.iter().filter(|row| row.unit() == unit).map(|row| format!("{row:?}")).collect();
        // Version 2 allows the step to held; the unit's mod, of version 1, does not.
        let to_held = writer.apply(world.moves(unit, "held")?).await;
        support::say!("immutable_c: the move {}; the unit's start row equal before and after: {}; the unit to held under its mod: {}", said(&moved), before == after, said(&to_held));
        if is_applied(&moved) && before.len() == 1 && before == after && refused_by(&to_held, &STEP) { Ok(()) } else { Err(Failure::unequal("the move, the unit's one start row after it, and the unit's step to held", &("Applied", &before, STEP), &(&moved, &after, &to_held))) }
    })
}
