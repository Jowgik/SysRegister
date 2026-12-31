//! A refused move of a wall names, for each unit that breaks the version moved to, what breaks and the change that brings it to the
//! version (founder, 2026-11-27: "refusal without suggestion is worthless"; design.md 4.7), each check on a database of its own on the
//! server `DATABASE_URL` names. The versions: "listing" 1 names open, sold and held, with a step from sold back to open; version 2 drops
//! sold. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Command, Founding, Starting};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::Held;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::suggest::{Breaks, Said, Suggestion};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use fixture::lane::{start_rows, versions_of};
use fixture::outcome::{refused, was_applied};
pub(crate) use fixture::world::AGENT;
use support::failure::Failure;
use support::project::{World,declares_version, engine_on, project_of, run};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

mod data_step;

pub(crate) const KIND: &str = "listing";
pub(crate) const MOVE: Cause = Cause::Kind(Rule::MoveBreaksUnit);

/// Version 1 of "listing": open, then sold or held, and a step from sold back to open.
fn with_sold(state: Uuid, mark: Sensitivity) -> Result<Entity, Failure> {
    Ok(Entity::new(state, "open", mark, Access::Open)
        .and_then(|kind| kind.then("open", "sold"))
        .and_then(|kind| kind.then("sold", "open"))
        .and_then(|kind| kind.then("open", "held"))?)
}

/// Version 2 of "listing": open, then held; sold is dropped.
fn without_sold(state: Uuid, mark: Sensitivity) -> Result<Entity, Failure> {
    Ok(Entity::new(state, "open", mark, Access::Open).and_then(|kind| kind.then("open", "held"))?)
}

/// The two versions of "listing" a project declares, under the state attribute `state`, its facts marked `mark`.
fn declared(project: Uuid, state: Uuid, mark: Sensitivity) -> Result<(Version<Entity>, Version<Entity>), Failure> {
    let (shelf, first) = Shelf::<Entity>::of(project).declared(KIND, with_sold(state, mark.clone())?)?;
    let (_shelf, second) = shelf.declared(KIND, without_sold(state, mark)?)?;
    Ok((first, second))
}

/// A wall founded on `walls` with its state declared and version 1 of "listing" carried in: the writer, versions 1 and 2.
pub(crate) async fn founded(walls: &Walls, world: &mut World) -> Result<(Writer, Version<Entity>, Version<Entity>), Failure> {
    let (pwriter, project, agent_declared) = project_of(walls, world, &[]).await?;
    let foundation = walls.foundation(Clock::System).await?;
    world.wall = foundation.wall();
    let agent_kind = Shelf::<unit::agent::Agent>::of(world.project)
        .declared(AGENT, unit::agent::Agent::new(world.state, "active", Sensitivity::NotSensitive, Access::Open)?)?
        .1;
    let first = Starting::of_version(&agent_kind)?;
    world.agent = first.unit();
    let mut founding = Founding::new(world.signer()?, String::from("founds the wall"), first, &Carried::moved(world.project, &agent_kind, agent_declared, [&world.state_declared()?])?)?
        .declaring(world.state_declared()?);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let (writer, outcome) = Box::pin(walls.found(foundation, world.origin_key()?.public(), Command::try_from(founding)?)).await?;
    was_applied(&Ok(outcome), "the founding act")?;
    let (first_version, second_version) = declared(world.project, world.state, Sensitivity::NotSensitive)?;
    for version in [&first_version, &second_version] {
        let declaring = declares_version(walls, &pwriter, &project, version).await?;
        let _replaced = world.sealed.lock()?.insert((version.name().to_owned(), version.version()), declaring);
    }
    was_applied(&writer.apply(world.carries(&first_version)?).await, "the wall moves to listing")?;
    Ok((writer, first_version, second_version))
}

/// A unit started under `kind` in open by its own act, then moved to `to` when it is not open: its id.
pub(crate) async fn started_in(writer: &Writer, world: &World, kind: &Version<Entity>, to: &str) -> Result<Uuid, Failure> {
    let starting = world.listed(kind)?;
    was_applied(&writer.apply(world.command("starts a listing")?.starting(starting.clone())).await, "a start")?;
    if to != "open" {
        was_applied(&writer.apply(world.moves(starting.unit(), to)?).await, "a move of the unit")?;
    }
    Ok(starting.unit())
}

/// A wall with two units in sold, which version 2 drops, and one in open.
pub(crate) struct Stuck {
    pub(crate) writer: Writer,
    pub(crate) world: World,
    pub(crate) second: Version<Entity>,
    pub(crate) sold: [Uuid; 2],
    pub(crate) open: Uuid,
}

pub(crate) async fn stuck(walls: &Walls) -> Result<Stuck, Failure> {
    let mut world = World::new();
    let (writer, base, second) = founded(walls, &mut world).await?;
    let first = started_in(&writer, &world, &base, "sold").await?;
    let next = started_in(&writer, &world, &base, "sold").await?;
    let open = started_in(&writer, &world, &base, "open").await?;
    let mut sold = [first, next];
    sold.sort();
    Ok(Stuck { writer, world, second, sold, open })
}

/// What a unit in sold breaks of version 2: its state is not in the version, and one step reaches open.
pub(crate) fn sold_breaks(state: Uuid) -> Breaks {
    Breaks::StateNotNamed { attribute: state, state: Said::Value(String::from("sold")), named: vec![String::from("held"), String::from("open")], reachable: vec![String::from("open")] }
}

#[test]
fn correct_a_refused_move_names_each_unit_with_the_state_it_stands_in_and_the_states_the_version_names() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let done = refused(held.writer.apply(held.world.carries(&held.second)?).await, &MOVE, "the move to version 2")?;
        let suggested: Vec<(Uuid, Breaks)> = done.suggestions().iter().map(|suggestion| (suggestion.unit(), suggestion.breaks().clone())).collect();
        let want: Vec<(Uuid, Breaks)> = held.sold.iter().map(|unit| (*unit, sold_breaks(held.world.state))).collect();
        support::say!("correct: the move is refused, naming {} units: {:?}", done.suggestions().len(), done.suggestions().iter().map(Suggestion::says).collect::<Vec<String>>());
        if suggested == want && done.blockers() == held.sold && !done.blockers().contains(&held.open) { Ok(()) } else { Err(Failure::unequal("the suggestions and the blockers, the units in sold alone", &(&want, &held.sold), &(&suggested, done.blockers()))) }
    })
}

#[test]
fn correct_each_suggestion_says_what_breaks_and_the_change_in_words() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let done = refused(held.writer.apply(held.world.carries(&held.second)?).await, &MOVE, "the move to version 2")?;
        let words: Vec<String> = done.suggestions().iter().map(Suggestion::says).collect();
        let each = words.iter().zip(held.sold).all(|(text, unit)| text.contains(&unit.to_string()) && text.contains("`sold`") && text.contains("is not in the new version") && text.contains("\"open\""));
        if words.len() == 2 && each { Ok(()) } else { Err(Failure::unequal("the words of the two suggestions", "each its unit, `sold`, \"is not in the new version\" and \"open\"", &words)) }
    })
}

#[test]
fn privacy_a_sensitive_state_is_named_by_its_attribute_and_its_value_is_never_said() -> Result<(), Failure> {
    let (project, state) = (base::id::issue(), base::id::issue());
    let (marked_first, marked_second) = declared(project, state, Sensitivity::Sensitive)?;
    let (plain_first, plain_second) = declared(project, state, Sensitivity::NotSensitive)?;
    let marked = Breaks::state_of(&Held::Entity(marked_first), &Held::Entity(marked_second), state, "sold");
    let plain = Breaks::state_of(&Held::Entity(plain_first), &Held::Entity(plain_second), state, "sold");
    let words = Suggestion::of(base::id::issue(), marked.clone()).says();
    support::say!("privacy: {words}");
    match (&marked, &plain) {
        (Breaks::StateNotNamed { attribute, state: Said::Withheld, .. }, Breaks::StateNotNamed { state: Said::Value(value), .. })
            if *attribute == state && value == "sold" && !words.contains("sold") && words.contains(&state.to_string()) =>
        {
            Ok(())
        }
        other => Err(Failure::unequal("the sensitive state, the plain one, and the words said", "the first withheld, the second said, and the words naming the attribute alone", &(other, &words))),
    }
}

#[test]
fn deterministic_the_suggestions_come_in_the_order_of_the_units_and_the_same_move_asked_again_is_refused_the_same() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let first = refused(held.writer.apply(held.world.carries(&held.second)?).await, &MOVE, "the first move")?;
        let again = held.writer.apply(held.world.carries(&held.second)?).await;
        let units: Vec<Uuid> = first.suggestions().iter().map(Suggestion::unit).collect();
        let mut ordered = units.clone();
        ordered.sort();
        let repeated = matches!(&again, Ok(engine::outcome::Outcome::Repeated(done)) if done.cause() == MOVE);
        if units == ordered && units == held.sold && repeated { Ok(()) } else { Err(Failure::unequal("the units in the order of their ids, and the same move asked again", &(&held.sold, "Repeated", MOVE), &(&units, &again))) }
    })
}

#[test]
fn atomic_a_refused_move_with_suggestions_writes_no_version_of_any_unit() -> Result<(), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let held = stuck(&walls).await?;
        let before = (versions_of(&walls, &held.writer, held.sold[0]).await?, versions_of(&walls, &held.writer, held.sold[1]).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        let outcome = held.writer.apply(held.world.carries(&held.second)?).await;
        let after = (versions_of(&walls, &held.writer, held.sold[0]).await?, versions_of(&walls, &held.writer, held.sold[1]).await?, format!("{:?}", start_rows(&walls, &held.writer).await?));
        if before == after && before.0 == [1, 2] && before.1 == [1, 2] { Ok(()) } else { Err(Failure::unequal("the versions 1 and 2 of each unit and the start rows after the move", &before, &after).within(&outcome)) }
    })
}
