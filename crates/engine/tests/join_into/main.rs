//! An operation that starts a booking and joins it into a class that stands is one act (ADR 0020, decision 3; docs/design.md 4.2): the
//! writer expands it to one start and one primitive join, and the rule of the class is judged on the act as a whole. The grammar, with
//! no database, is `crates/unit/tests/join_into.rs`. Every check runs against the Postgres `DATABASE_URL` names, each in a database of
//! its own. No assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod scene;

use engine::cause::Cause;
use engine::kind_rules::refusal::Rule;
use fixture::lane::start_rows;
use fixture::outcome::{applied, denied, run};
use node::change::Step;
use node::member::Member;
use operators::refusal::Refusal as OperatorRefusal;
use scene::{BOOKING, Scene};
use support::failure::Failure;
use unit::refusal::Refusal;

/// The act starts one booking and its one membership row joins that booking into the class handed in.
#[test]
fn atomic_a_booking_started_and_joined_into_a_class_that_stands_is_one_act() -> Result<(), Failure> {
    run(async {
        let scene = Scene::classes().await?;
        let class = scene.opens(2).await?;
        let done = applied(scene.writer.apply(scene.books("book", class)?).await, "a booking into the class")?;
        let started: Vec<_> = start_rows(&scene.lane.walls, &scene.writer).await?.into_iter().filter(|row| row.tx() == done.transaction()).collect();
        let [booking] = started.as_slice() else { return Err(Failure::unequal("the units the act started", BOOKING, &started)) };
        let got: Vec<_> = scene.changes(done.transaction()).await?.iter().map(|change| (change.node(), change.member(), change.step(), change.count_after())).collect();
        let want = vec![(class, Member::Record(booking.unit()), Step::Join, 2)];
        if got == want { Ok(()) } else { Err(Failure::unequal("the memberships of the act", &want, &got)) }
    })
}

/// A booking past the spots of the class is refused by the class's own rule, and the act starts nothing.
#[test]
fn enforced_a_booking_past_the_spots_of_the_class_is_refused_whole() -> Result<(), Failure> {
    run(async {
        let scene = Scene::classes().await?;
        let class = scene.opens(1).await?;
        let before = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        let full = Cause::Kind(Rule::Unit(Refusal::Operator(OperatorRefusal::MustBeLessOrEqual)));
        denied(scene.writer.apply(scene.books("book", class)?).await, &full, "a second booking of a class of one spot")?;
        let after = start_rows(&scene.lane.walls, &scene.writer).await?.len();
        if after == before { Ok(()) } else { Err(Failure::unequal("the units the wall holds after the refused act", &before, &after)) }
    })
}

/// A node parameter typed by a kind that is no membership kind is refused where the wall holds the kinds, whatever unit is handed in.
#[test]
fn enforced_a_node_parameter_of_a_kind_of_units_is_refused_jg1253() -> Result<(), Failure> {
    run(async {
        let scene = Scene::classes().await?;
        let _class = scene.opens(2).await?;
        let rows = start_rows(&scene.lane.walls, &scene.writer).await?;
        let booking = rows.iter().find(|row| row.under().name() == BOOKING).ok_or_else(|| Failure::missing("the booking of the class", &rows))?;
        denied(scene.writer.apply(scene.books("book beside", booking.unit())?).await, &Cause::Kind(Rule::UnitOfNoKindInForce), "a booking handed in as the node")
    })
}
