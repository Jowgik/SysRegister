//! An operation that starts a unit and then states or takes back facts of it is one act (docs/design.md 4.1, 4.2;
//! docs/handover/2026-12-28-dev-list.md, issue 3): the booking it requests and confirms has one start and one version, which holds what
//! the act leaves, and every rule of its kind judges the change as it judges a change of any unit. The check of the declaration, with no
//! database, is `crates/unit/tests/steps_made_units.rs`. Every check runs against the Postgres `DATABASE_URL` names, each in a database
//! of its own. No assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod scene;

use action::operation::Operation as Primitive;
use base::fact::FactValue;
use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::writer::Clock;
use fixture::image::image;
use fixture::lane::{recorded, start_rows, versions_of};
use fixture::outcome::{applied, denied, run};
use record::refusal::Refusal as RecordRefusal;
use scene::{BOOKING, Scene};
use support::failure::Failure;
use transaction::refusal::Refusal as TransactionRefusal;
use unit::refusal::Refusal;

#[test]
fn atomic_a_booking_requested_and_confirmed_by_one_operation_is_one_act_of_one_start_and_one_version() -> Result<(), Failure> {
    run(async {
        let scene = Scene::booking().await?;
        let done = applied(scene.writer.apply(scene.books("book", "confirmed")?).await, "request and confirm")?;
        let started: Vec<_> = start_rows(&scene.lane.walls, &scene.writer).await?.into_iter().filter(|row| row.tx() == done.transaction()).collect();
        let [booking] = started.as_slice() else { return Err(Failure::unequal("the units the act started", &1, &started)) };
        if booking.under().name() != BOOKING {
            return Err(Failure::unequal("the kind of the unit started", BOOKING, booking.under()));
        }
        let versions = versions_of(&scene.lane.walls, &scene.writer, booking.unit()).await?;
        if versions != vec![1] {
            return Err(Failure::unequal("the versions of the booking", &[1], &versions));
        }
        let mut want = vec![(scene.world.attribute, FactValue::text("confirmed")?), (scene.note, FactValue::text("a note")?)];
        want.sort_by_key(|(attribute, _value)| *attribute);
        let got = scene.asserted(booking.unit()).await?;
        if got == want { Ok(()) } else { Err(Failure::unequal("the facts the booking states", &want, &got)) }
    })
}

#[test]
fn enforced_the_change_of_a_unit_the_act_starts_is_judged_by_its_kind_and_a_refused_one_starts_nothing() -> Result<(), Failure> {
    run(async {
        let scene = Scene::booking().await?;
        let before = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        let kind = |refusal: Refusal| Cause::Kind(Rule::Unit(refusal));
        denied(scene.writer.apply(scene.books("book", "lost")?).await, &Cause::Kind(Rule::StateStepNotAllowed), "a step the kind does not name")?;
        denied(scene.writer.apply(scene.books("book", "requested")?).await, &Cause::Transaction(TransactionRefusal::ChangesNothing), "the state the start gave, stated again")?;
        denied(scene.writer.apply(scene.books("book stray", "confirmed")?).await, &kind(Refusal::AttributeNotInKind), "a fact the kind does not describe")?;
        denied(scene.writer.apply(scene.books("unbook", "requested")?).await, &kind(Refusal::StateMissing), "the state taken back")?;
        denied(scene.writer.apply(scene.books("book twice", "confirmed")?).await, &Cause::of_record(RecordRefusal::FactAttributeRepeated), "the state stated by two steps")?;
        let after = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        if after == before { Ok(()) } else { Err(Failure::unequal("the units the wall holds after the refused acts", &before, &after)) }
    })
}

#[test]
fn correct_a_fact_the_start_states_and_a_later_step_takes_back_is_not_held() -> Result<(), Failure> {
    run(async {
        let scene = Scene::booking().await?;
        let done = applied(scene.writer.apply(scene.books("book unnoted", "confirmed")?).await, "a note stated and taken back")?;
        let rows = start_rows(&scene.lane.walls, &scene.writer).await?;
        let booking = rows.iter().find(|row| row.tx() == done.transaction()).ok_or_else(|| Failure::missing("start row of the booking", &rows))?;
        let want = vec![(scene.world.attribute, FactValue::text("confirmed")?)];
        let got = scene.asserted(booking.unit()).await?;
        if got == want { Ok(()) } else { Err(Failure::unequal("the facts the booking states", &want, &got)) }
    })
}

#[test]
fn deterministic_the_act_replays_to_the_same_outcomes_and_rows_and_the_seal_finds_nothing() -> Result<(), Failure> {
    run(async {
        let scene = Scene::booking().await?;
        for to in ["confirmed", "lost", "confirmed"] {
            // Each outcome is kept by the scene's record of what it ran (`ran`) and compared with the replay below.
            let _kept_by_ran: Outcome = scene.runs(scene.books("book", to)?).await?;
        }
        let (commands, outcomes) = scene.ran()?;
        let findings = scene.findings().await?;
        if findings != 0 {
            return Err(Failure::unequal("the findings of the seal", &0, &findings));
        }
        let by = recorded(&scene.lane.walls, &scene.writer).await?;
        let second = scene.lane.sharing().await?;
        let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed: Vec<Outcome> = vec![scene.world.founded()?];
        for command in commands {
            replayed.push(again.apply(command).await?);
        }
        if outcomes != replayed {
            return Err(Failure::unequal("the answers of the replay", &outcomes, &replayed));
        }
        let (first, replay) = (image(&scene.lane.walls, &scene.writer).await?, image(&second.walls, &again).await?);
        if first == replay { Ok(()) } else { Err(Failure::unequal("the rows the replay holds", &first, &replay)) }
    })
}

/// The grant every operation of the scene is called under: each starts its booking.
const GRANT: Primitive = Primitive::Start;
