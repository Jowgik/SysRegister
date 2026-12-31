//! Item 3: a unit's kind and version are a property of the unit, held once in its version and covered by its hash (design.md section 4
//! and 4.7: "A unit's hash covers the kind and version it holds"). The property is `record::start::Under`, held in the unit's start row
//! (`units.kind`, `units.kind_version`).

use unit::records::Stateful;
use crate::common::{applied, ok, run, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{LISTING, Scene, listing, text};
use base::fact::FactValue;
use base::id::Uuid;
use engine::cause::Cause;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::refusal::Rule;
use base::fact::Fact;
use record::fact::Statement;
use record::line::Lines;
use record::start::{Born, Start, Under};
use seal::table::Table as SealTable;
use seal::verify::Finding;
use record::state::{Last, VersionRow};
use record::value::{Holdings, Permit, Sides};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use support::failure::Failure;
use tokio::sync::Barrier;
use unit::records::Entity;
use unit::shelf::Shelf;
use fixture::carry::Project;
use engine::kind_rules::kinds::HeldKind;

/// Version 1 to `count` of the listing kind, each naming the same states, as the project would declare them.
async fn chain(scene: &Scene, count: usize) -> Result<Vec<unit::shelf::Version<Entity>>, Failure> {
    let mut shelf = Shelf::<Entity>::of(scene.pwriter.wall());
    let mut versions = Vec::new();
    for _number in 0..count {
        let (next, version) = shelf.declared(LISTING, listing(&scene.names)?)?;
        shelf = next;
        scene.declare(&version).await?;
        versions.push(version);
    }
    Ok(versions)
}

/// The first version leaf of a unit started under `under`, its wall, transaction, id, time and facts the same.
fn first_leaf(under: Under) -> Result<[u8; 32], Failure> {
    let (wall, tx, unit) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
    let sides = Sides::declare(Permit::Refused, Permit::Refused);
    let held = Holdings::of(&record::path::Nets::of(wall, tx, &[])?, &BTreeMap::new(), &BTreeMap::new(), &mut Lines::begin())?;
    let fact = Statement::assert(Fact::of(Uuid::from_u128(4), FactValue::text("open")?));
    let started = Start::begin(wall, tx, unit, Born::of(sides, under), &mut Lines::begin(), &[fact], &held)?;
    let made = VersionRow::following(&Last::Never, started.changes(), wall, tx, 1_000_000)?;
    Ok(made.row().leaf())
}

#[test]
fn immutable_i3_a_kind_version_of_a_start_row_changed_around_the_engine_is_named_by_the_seal_and_a_later_act_leaves_it() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let start = scene.listed(5, 10)?;
        let done = applied(scene.writer.apply(scene.starts(&start)?).await, "a listing starts")?;
        ok(scene.writer.apply(scene.stepping(start.unit(), "sold")?).await, "the listing is sold")?;
        let kept = scene.held_starts().await?.iter().find(|row| row.unit() == start.unit()).map(|row| (row.under().name().to_owned(), row.under().version()));
        if kept != Some((String::from(LISTING), 1)) {
            return Err(Failure::unequal("the kind and version the unit holds after a later act", &Some((LISTING, 1)), &kept));
        }
        if scene.findings(&scene.writer).await? != 0 {
            return Err(Failure::standing("findings of a clean wall", scene.report(&scene.writer).await?.findings()));
        }
        let commit = scene.commit_of(&scene.writer, done.transaction()).await?;
        let touched = scene.forge_version(start.unit(), 7).await?;
        let found = scene.report(&scene.writer).await?;
        let want = [Finding::RowChanged { commit, table: SealTable::UnitVersions }, Finding::RowChanged { commit, table: SealTable::Units }];
        support::say!("[immutable_i3] kind version of one start row changed around the engine: {touched} row, findings {:?}", found.findings());
        if touched == 1 && found.findings() == want { Ok(()) } else { Err(Failure::unequal("the rows touched and the findings", &(1_i32, &want), &(touched, found.findings()))) }
    })
}

#[test]
fn deterministic_i3_units_pinned_to_two_versions_replay_to_the_same_property_and_a_swapped_order_differs() -> Result<(), Failure> {
    run(async {
        let scene = Scene::bare().await?;
        let versions = chain(&scene, 2).await?;
        let (first, second) = (versions.first().ok_or_else(|| Failure::missing("version 1", &versions))?, versions.get(1).ok_or_else(|| Failure::missing("version 2", &versions))?);
        let (one, two) = (scene.listed(5, 10)?, crate::scene::started(second)?.stating(text(scene.names.state, "open")?).stating(crate::scene::number(scene.names.price, 1)).stating(crate::scene::number(scene.names.asking, 2)));
        let list = vec![scene.setup()?.into(), scene.moving(first)?, scene.starts(&one)?, scene.moving(second)?, scene.starts(&two)?];
        let (ran, applied) = same_in_order(&scene, &list).await?;
        let held: Vec<(String, i64)> = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).map(|row| (row.under().name().to_owned(), row.under().version())).collect();
        support::say!("[deterministic_i3] replayed {ran} acts, {applied} applied; the first run's listing start rows hold {held:?}");
        let mut sorted = held;
        sorted.sort();
        if ran == applied && sorted == [(String::from(LISTING), 1), (String::from(LISTING), 2)] {
            let other = Scene::bare().await?;
            let version = other.version_of(LISTING, listing(&other.names)?)?;
            other.declare(&version).await?;
            let list = vec![other.setup()?.into(), other.moving(&version)?, other.starts(&other.listed(5, 10)?)?];
            swapped_differs(&other, &list, 1, 2).await
        } else {
            Err(Failure::unequal("the acts applied, every act run, and the kinds the listing start rows hold", &(ran, [(LISTING, 1_i32), (LISTING, 2_i32)]), &(applied, sorted)))
        }
    })
}

#[test]
fn ssot_i3_the_version_a_unit_holds_is_the_one_its_wall_took_and_a_later_move_rewrites_no_unit() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 2).await?;
        let (first, second) = (versions.first().ok_or_else(|| Failure::missing("version 1", &versions))?, versions.get(1).ok_or_else(|| Failure::missing("version 2", &versions))?);
        scene.take(first).await?;
        let start = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing under version 1")?;
        let before = scene.held_starts().await?;
        scene.take(second).await?;
        let after = scene.held_starts().await?;
        let held = after.iter().find(|row| row.unit() == start.unit()).map(|row| row.under().version());
        let facts: Vec<record::fact::FactRow<base::mark::Read>> = crate::common::rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
        let stated = facts.iter().filter(|row| row.unit() == start.unit()).count();
        support::say!("[ssot_i3] start row version {held:?} after the wall moved to 2; the unit states {stated} facts (its state, price and asking, no kind fact)");
        if before == after && held == Some(1) && stated == 3 { Ok(()) } else { Err(Failure::unequal("the start rows after the move, the unit's version and the count of facts it states", &(before, Some(1_i32), 3_i32), &(after, held, stated))) }
    })
}

#[test]
fn connected_i3_a_unit_of_version_two_traces_to_the_wall_act_that_took_it_and_the_project_act_that_declared_it() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 2).await?;
        for version in &versions {
            scene.take(version).await?;
        }
        let start = crate::scene::started(versions.get(1).ok_or_else(|| Failure::missing("version 2", &versions))?)?.stating(text(scene.names.state, "open")?).stating(crate::scene::number(scene.names.price, 1)).stating(crate::scene::number(scene.names.asking, 2));
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing under version 2")?;
        let held = scene.held_starts().await?.iter().find(|row| row.unit() == start.unit()).map(|row| row.under().clone()).ok_or_else(|| Failure::missing("start row of the unit", &start.unit()))?;
        let key = |each: &Carried| -> (String, i64, Vec<u8>) {
            let row = each.row(Uuid::nil(), Uuid::nil());
            (row.name().to_owned(), row.version(), row.held().encoded())
        };
        let moved = scene.carried_by(&scene.writer).await?;
        let of_the_unit = |each: &Carried| -> bool {
            let (name, version, _body) = key(each);
            name == held.name() && version == held.version()
        };
        let taken = moved.iter().find(|each| each.act() == Act::Moved && each.project() == scene.pwriter.wall() && of_the_unit(each)).ok_or_else(|| Failure::missing("move act that carries the unit's version", &held))?;
        let declared = scene.carried_by(&scene.pwriter).await?.iter().any(|each| each.act() == Act::Declared && key(each) == key(taken));
        support::say!("[connected_i3] the unit's start row holds ({}, {}); a wall act moved to it; the project declared it: {declared}", held.name(), held.version());
        if declared { Ok(()) } else { Err(Failure::missing("project act that declared the version the unit holds", &held)) }
    })
}

#[test]
fn correct_i3_the_first_leaf_of_a_unit_covers_the_kind_and_the_version_it_holds() -> Result<(), Failure> {
    let base = first_leaf(Under::of("listing", 1)?)?;
    let other_kind = first_leaf(Under::of("account", 1)?)?;
    let other_version = first_leaf(Under::of("listing", 2)?)?;
    let again = first_leaf(Under::of("listing", 1)?)?;
    support::say!("[correct_i3] the same unit started under (listing, 1), (account, 1), (listing, 2) and (listing, 1) again: leaf equal to the first: {}, {}, {}", other_kind == base, other_version == base, again == base);
    if again != base {
        return Err(Failure::unequal("the leaf of the same start again", &base, &again));
    }
    // A leaf equal to the first means the unit's version leaf (record/src/state.rs, `made`) does not cover the kind or the version it
    // holds: only the start row's cells (the seal) and the command's hash would.
    if other_kind != base && other_version != base { Ok(()) } else { Err(Failure::unequal("the leaves of a start of another kind and of another version", "each another leaf than the first", &(base, other_kind, other_version))) }
}

#[test]
fn enforced_i3_a_start_is_pinned_to_a_version_the_wall_holds_and_never_to_a_later_one() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let versions = chain(&scene, 2).await?;
        scene.take(versions.first().ok_or_else(|| Failure::missing("version 1", &versions))?).await?;
        let later = crate::scene::started(versions.get(1).ok_or_else(|| Failure::missing("version 2", &versions))?)?.stating(text(scene.names.state, "open")?);
        crate::common::denied(scene.writer.apply(scene.starts(&later)?).await, &Cause::Kind(Rule::UnitOfNoKindInForce), "version 2 before the wall took it")?;
        scene.take(versions.get(1).ok_or_else(|| Failure::missing("version 2", &versions))?).await?;
        ok(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "a start under version 1 after the move: old entries keep their version")?;
        let held: Vec<i64> = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).map(|row| row.under().version()).collect();
        if held == [1] { Ok(()) } else { Err(Failure::unequal("the versions the start rows hold", &[1_i32], &held)) }
    })
}

#[test]
fn atomic_i3_a_move_a_unit_breaks_is_refused_whole_and_the_unit_keeps_its_version() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (shelf, first) = Shelf::<Entity>::of(scene.pwriter.wall()).declared(LISTING, listing(&scene.names)?)?;
        let narrow = Entity::new(scene.names.state, "new", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.then("new", "old"))?;
        let second = shelf.declared(LISTING, narrow)?.1;
        scene.declare(&first).await?;
        scene.declare(&second).await?;
        scene.take(&first).await?;
        let start = scene.listed(5, 10)?;
        ok(scene.writer.apply(scene.starts(&start)?).await, "a listing")?;
        let before = (scene.held_starts().await?, scene.carried_by(&scene.writer).await?.len());
        crate::common::denied(scene.writer.apply(scene.moving(&second)?).await, &Cause::Kind(Rule::MoveBreaksUnit), "a version that names no state the unit is in")?;
        let after = (scene.held_starts().await?, scene.carried_by(&scene.writer).await?.len());
        if before == after { Ok(()) } else { Err(Failure::unequal("the start rows and the count of kind acts after a refused move", &before, &after)) }
    })
}

#[test]
fn isolated_i3_moving_one_wall_to_a_version_changes_no_start_row_of_another() -> Result<(), Failure> {
    run(async {
        let (one, two) = (Scene::new().await?, Scene::new().await?);
        let versions = chain(&one, 2).await?;
        let other = chain(&two, 2).await?;
        one.take(versions.first().ok_or_else(|| Failure::missing("version of this place", &versions))?).await?;
        two.take(other.first().ok_or_else(|| Failure::missing("version 1", &other))?).await?;
        ok(two.writer.apply(two.starts(&two.listed(5, 10)?)?).await, "the second wall starts a listing")?;
        let before = two.held_starts().await?;
        one.take(versions.get(1).ok_or_else(|| Failure::missing("version of this place", &versions))?).await?;
        let after = two.held_starts().await?;
        if before == after { Ok(()) } else { Err(Failure::unequal("the second wall's start rows after the first wall moved", &before, &after)) }
    })
}

#[test]
fn concurrent_i3_a_wall_moves_through_twenty_versions_while_units_start_under_the_version_before_each_move() -> Result<(), Failure> {
    run(async {
        let scene = Arc::new(Scene::new().await?);
        let versions = Arc::new(chain(&scene, 21).await?);
        scene.take(versions.first().ok_or_else(|| Failure::missing("version of this place", &versions))?).await?;
        for round in 1..=20_usize {
            let barrier = Arc::new(Barrier::new(2));
            let moving = {
                let (scene, versions, barrier) = (Arc::clone(&scene), Arc::clone(&versions), Arc::clone(&barrier));
                tokio::spawn(async move {
                    let next = versions.get(round).ok_or_else(|| Failure::missing("next version at the place", &round))?;
                    let command = scene.moving(next)?;
                    let _wait = barrier.wait().await;
                    ok(scene.writer.apply(command).await, "the move")
                })
            };
            let starting = {
                let (scene, versions, barrier) = (Arc::clone(&scene), Arc::clone(&versions), Arc::clone(&barrier));
                tokio::spawn(async move {
                    let held = round.checked_sub(1).and_then(|place| versions.get(place)).ok_or_else(|| Failure::missing("version in force in the round", &round))?;
                    let start = crate::scene::started(held)?.stating(text(scene.names.state, "open")?).stating(crate::scene::number(scene.names.price, 1)).stating(crate::scene::number(scene.names.asking, 2));
                    let command = scene.starts(&start)?;
                    let _wait = barrier.wait().await;
                    ok(scene.writer.apply(command).await, "the start")
                })
            };
            moving.await?.map_err(|failure| failure.within(&round))?;
            starting.await?.map_err(|failure| failure.within(&round))?;
        }
        let mut held: Vec<i64> = scene.held_starts().await?.iter().filter(|row| row.under().name() == LISTING).map(|row| row.under().version()).collect();
        held.sort_unstable();
        let want: Vec<i64> = (1..=20).collect();
        support::say!("[concurrent_i3] 20 rounds, a move and a start together: the start rows hold versions {held:?}");
        if held == want { Ok(()) } else { Err(Failure::unequal("the versions the start rows hold", &want, &held)) }
    })
}

#[test]
fn audited_i3_a_unit_started_under_a_version_names_its_agent_through_its_trigger() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let _five = scene.five().await?;
        let done = applied(scene.writer.apply(scene.starts(&scene.listed(5, 10)?)?).await, "a listing starts")?;
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, done.transaction()).await?;
        let held = triggers(&scene.lane.walls, &scene.writer).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger of the act", &trigger))?;
        if named.agent() == scene.world.agent { Ok(()) } else { Err(Failure::unequal("the agent the act names, the one that proved it", &scene.world.agent, &named.agent())) }
    })
}

#[test]
fn load_i3_ten_thousand_start_rows_read_back_with_their_kind_and_the_seal_verifies_them() -> Result<(), Failure> {
    run(async {
        const UNITS: usize = 10_000;
        let scene = Arc::new(Scene::new().await?);
        let _five = scene.five().await?;
        for _act in 0..UNITS.div_ceil(166) {
            let mut command = scene.world.command("starts units", Vec::new())?;
            for _unit in 0_i32..166_i32 {
                command = command.starting(scene.listed(5, 10)?);
            }
            ok(scene.writer.apply(command).await, "an act of starts")?;
        }
        let began = Instant::now();
        let starts = scene.held_starts().await?;
        let read = began.elapsed().as_millis();
        let listings = starts.iter().filter(|row| row.under().name() == LISTING && row.under().version() == 1).count();
        let began = Instant::now();
        let findings = scene.findings(&scene.writer).await?;
        let verified = began.elapsed().as_millis();
        support::say!("[load_i3] {} start rows read back in {read} ms ({listings} under (listing, 1)); the seal verified the wall in {verified} ms with {findings} findings", starts.len());
        support::say!("[load_i3] local figure only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        if listings >= UNITS && findings == 0 { Ok(()) } else { Err(Failure::unequal("the listing start rows, at least the units started, and the findings of the seal", &(UNITS, 0_i32), &(listings, findings))) }
    })
}

#[test]
fn private_i3_the_leaf_a_unit_holds_is_over_ciphertext_for_a_fact_its_kind_marks_sensitive() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let stored = crate::scene::sensitive_as_stored(&scene).await?;
        support::say!("[private_i3] the fact its kind marks Sensitive, which the unit's leaf is over, is stored as the plain text: {}", stored == b"secret name");
        // No ciphertext, against design.md section 10.
        if stored == b"secret name" { Err(Failure::standing("facts a kind marks Sensitive whose plain text the leaf of a unit is over", &["secret name"])) } else { Ok(()) }
    })
}
