//! The end of a kind on a wall (design.md 4.7; founder, 2026-12-29: "our code is additive, so if a kind is dropped, the additive nature must
//! allow dev to retire it properly deprecation window and retirement"; "both. we set a 3 month window and dev can extend or shorten it."):
//! an act deprecates a kind for three months from its own time, the developer moves the end or takes it back, and from the end on an act
//! that starts or changes a unit of the kind is refused JG1297 while its units still read. Each check runs on a database of its own on the
//! server `DATABASE_URL` names; no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use base::id::Uuid;
use base::time::{Date, MICROS_PER_SECOND, months_after};
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::kind_rules::ending::{EndRefusal, EndStep, KindEnd};
use engine::kind_rules::kinds::Life;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::suggest::{Breaks, Suggestion};
use engine::outcome::{Applied, Outcome, Refused};
use engine::recorded::{Entry, Record};
use engine::writer::{Clock, Writer};
use fixture::carry::{Carrier as _, declares};
use fixture::lane::{Founded, Lane, connect, found, lane, recorded, versions_of};
use fixture::listing::{listing, stated, stepping};
use fixture::outcome::{applied, ok, refused, run, said};
use fixture::world::World;
use seal::publish::Publication;
use support::failure::{Failure, none, same};
use unit::records::Entity;
use unit::shelf::{Shelf, Version};

/// The kind the checks end.
const LISTING: &str = "listing";

/// A wall that holds version 1 of "listing" and one unit of it.
struct Shop {
    lane: Lane,
    founded: Founded,
    version: Version<Entity>,
    unit: Uuid,
}

fn retired() -> Cause {
    Cause::Ended(EndRefusal::KindRetired)
}

/// The act of `world` that takes the step `step` of the end of the kind `kind`, for `reason`.
fn ending(world: &World, kind: &str, step: EndStep, reason: &str) -> Result<Command, Failure> {
    let mut command = world.command(reason, Vec::new())?;
    for fact in KindEnd::of(kind, step).facts()? {
        command = command.action_stating(fact);
    }
    Ok(command)
}

impl Shop {
    async fn made() -> Result<Self, Failure> {
        let lane = lane().await?;
        let founded = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let project = founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &founded.world.wall))?;
        let state = founded.world.attribute;
        let (_shelf, version) = Shelf::<Entity>::of(project.world.wall).declared(LISTING, listing(state, &[("open", "sold"), ("sold", "open")])?)?;
        let sealed = declares(&lane.walls, project, &version).await?;
        ok(founded.writer.apply(founded.world.carries(&version, sealed)?).await, "the wall moves to the kind")?;
        let start = Starting::of_version(&version)?.stating(stated(state, "open")?);
        ok(founded.writer.apply(founded.world.starts(&start)?).await, "a listing starts")?;
        Ok(Self { lane, founded, version, unit: start.unit() })
    }

    /// The act that starts another listing.
    fn starting(&self) -> Result<Command, Failure> {
        self.founded.world.starts(&Starting::of_version(&self.version)?.stating(stated(self.founded.world.attribute, "open")?))
    }

    /// The act that takes the step `step` of the end of "listing" must apply.
    async fn takes(&self, step: EndStep, what: &str) -> Result<Applied, Failure> {
        applied(self.founded.writer.apply(ending(&self.founded.world, LISTING, step, what)?).await, what)
    }

    /// Where "listing" stands at `at`, as `writer` holds it.
    async fn life(writer: &Writer, at: i64) -> Result<Life, Failure> {
        Ok(writer.kinds().await?.life(LISTING, at))
    }

    /// The kind ends one second after its deprecation, and the unit is stepped to and fro until an act is refused: each applied act is
    /// before the end, and the refused one at it or after it. The end and that refusal.
    async fn outlived(&self) -> Result<(i64, Refused), Failure> {
        let deprecated = self.takes(EndStep::Deprecated, "deprecates the listing").await?;
        let at = deprecated.time().checked_add(MICROS_PER_SECOND).ok_or_else(|| Failure::overflow("one second after the deprecation"))?;
        let _moved = self.takes(EndStep::EndsAt(at), "shortens the window to a second").await?;
        for to in ["sold", "open"].into_iter().cycle() {
            match self.founded.writer.apply(stepping(&self.founded.world, self.unit, to)?).await {
                Ok(Outcome::Applied(done)) if done.time() < at => {}
                Ok(Outcome::Refused(done)) if done.time() >= at && done.cause() == retired() => return Ok((at, done)),
                other => return Err(Failure::unequal("an act before the end applied, or one from the end on refused", &at, &said(&other))),
            }
        }
        Err(Failure::missing("refusal of an act after the end", &at))
    }

    /// The seal finds nothing wrong, and every stored command run again makes the rows the wall holds.
    async fn replays(&self) -> Result<(), Failure> {
        let writer = &self.founded.writer;
        none("what the seal finds", self.lane.walls.verify(writer, &Publication::Nothing).await?.findings())?;
        let second = self.lane.sharing().await?;
        let record = Record::read(&self.lane.walls, writer).await?;
        none("what the determinism check finds", &Box::pin(record.check(&second.walls)).await?)
    }
}

#[test]
fn correct_a_deprecated_kind_ends_three_months_after_its_act_and_its_units_change_until_then() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let writer = &shop.founded.writer;
        let done = shop.takes(EndStep::Deprecated, "deprecates the listing").await?;
        let ends = months_after(done.time(), 3)?;
        same("the kind as the act leaves it", &Shop::life(writer, done.time()).await?, &Life::Deprecated { ends })?;
        same("the kind at its end", &Shop::life(writer, ends).await?, &Life::Retired { at: ends })?;
        ok(writer.apply(stepping(&shop.founded.world, shop.unit, "sold")?).await, "a listing is sold before the end")?;
        ok(writer.apply(shop.starting()?).await, "a listing starts before the end")?;
        shop.replays().await
    })
}

#[test]
fn enforced_from_its_end_on_a_unit_of_the_kind_is_neither_started_nor_changed_and_still_reads() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let (world, writer) = (&shop.founded.world, &shop.founded.writer);
        let (at, changed) = shop.outlived().await?;
        let ended = |unit: Uuid| vec![Suggestion::of(unit, Breaks::KindRetired { kind: String::from(LISTING), at })];
        same("what the refused change names", &changed.suggestions().to_vec(), &ended(shop.unit))?;
        let day = Date::of_time(at)?.text();
        match changed.suggestions() {
            [only] if only.says().contains(LISTING) && only.says().contains(&day) => {}
            other => return Err(Failure::unequal("the words of the refusal, the kind and the day it retired", &(LISTING, day), other)),
        }
        let started = refused(writer.apply(shop.starting()?).await, &retired(), "a listing starts after the end")?;
        same("how many units the refused start names", &started.suggestions().len(), &1)?;
        let back = refused(writer.apply(ending(world, LISTING, EndStep::Kept, "puts the listing back")?).await, &retired(), "a retired kind put back")?;
        same("what the refused step names, the act itself", &back.suggestions().to_vec(), &ended(back.transaction()))?;
        // The unit and its whole history read as they stood.
        let facts = shop.lane.walls.current_facts(writer, shop.unit).await?;
        same("the facts the unit states", &facts.len(), &1)?;
        if versions_of(&shop.lane.walls, writer, shop.unit).await?.is_empty() {
            return Err(Failure::missing("version of the retired kind's unit", &shop.unit));
        }
        shop.replays().await
    })
}

#[test]
fn deterministic_a_retired_kind_stays_retired_after_a_restart_and_its_refusal_is_answered_again() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let (at, _changed) = shop.outlived().await?;
        let asked = shop.starting()?;
        let first = refused(shop.founded.writer.apply(asked.clone()).await, &retired(), "a listing starts after the end")?;
        let Shop { lane, founded, .. } = shop;
        let header = recorded(&lane.walls, &founded.writer).await?;
        let _applied = founded.writer.close().await?;
        let walls = connect(&lane.url, 16, lane.keys.clone()).await?;
        let reopened = walls.open(&header, Clock::System).await?;
        same("the kind after a restart", &Shop::life(&reopened, at).await?, &Life::Retired { at })?;
        let again = refused(reopened.apply(asked).await, &retired(), "the refused start retried after a restart")?;
        same("the retried refusal", &again, &first)
    })
}

#[test]
fn audited_the_developer_shortens_and_lengthens_the_end_and_each_is_recorded_with_who_and_why() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let writer = &shop.founded.writer;
        let deprecated = shop.takes(EndStep::Deprecated, "deprecates the listing").await?;
        let mut taken = vec![(deprecated.transaction(), String::from("deprecates the listing"))];
        for (months, why) in [(1, "shortens the window to a month"), (12, "lengthens the window to a year")] {
            let ends = months_after(deprecated.time(), months)?;
            let done = shop.takes(EndStep::EndsAt(ends), why).await?;
            same("the kind's end after the act", &Shop::life(writer, done.time()).await?, &Life::Deprecated { ends })?;
            taken.push((done.transaction(), String::from(why)));
        }
        let record = Record::read(&shop.lane.walls, writer).await?;
        let mut held = Vec::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(header, _kept) if taken.iter().any(|(transaction, _why)| *transaction == header.id()) => held.push((header.id(), header.reason().to_owned())),
                Entry::Act(..) | Entry::Repeat(..) => {}
            }
        }
        same("the acts that ended the kind, each with its reason", &held, &taken)?;
        shop.replays().await
    })
}

#[test]
fn correct_a_kind_put_back_before_its_end_is_in_force_again() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let writer = &shop.founded.writer;
        let deprecated = shop.takes(EndStep::Deprecated, "deprecates the listing").await?;
        let _kept = shop.takes(EndStep::Kept, "puts the listing back").await?;
        same("the kind at the end it had", &Shop::life(writer, months_after(deprecated.time(), 3)?).await?, &Life::InForce)?;
        ok(writer.apply(shop.starting()?).await, "a listing starts once the kind is back")?;
        let again = shop.takes(EndStep::Deprecated, "deprecates the listing again").await?;
        same("the kind deprecated again, from the later act", &Shop::life(writer, again.time()).await?, &Life::Deprecated { ends: months_after(again.time(), 3)? })?;
        shop.replays().await
    })
}

#[test]
fn enforced_a_step_out_of_turn_is_refused_with_its_own_code() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let (world, writer) = (&shop.founded.world, &shop.founded.writer);
        let none_yet = Cause::Ended(EndRefusal::KindNotDeprecated);
        let _kept = refused(writer.apply(ending(world, LISTING, EndStep::Kept, "puts back a kind in force")?).await, &none_yet, "a kind in force put back")?;
        let unheld = Cause::Kind(Rule::UnitOfNoKindInForce);
        let _unheld = refused(writer.apply(ending(world, "nothing", EndStep::Deprecated, "deprecates a kind the wall lacks")?).await, &unheld, "a kind the wall lacks deprecated")?;
        let deprecated = shop.takes(EndStep::Deprecated, "deprecates the listing").await?;
        let twice = Cause::Ended(EndRefusal::KindDeprecated);
        let _twice = refused(writer.apply(ending(world, LISTING, EndStep::Deprecated, "deprecates it twice")?).await, &twice, "a kind deprecated twice")?;
        let passed = Cause::Ended(EndRefusal::KindEndPassed);
        let _passed = refused(writer.apply(ending(world, LISTING, EndStep::EndsAt(deprecated.time()), "ends it in the past")?).await, &passed, "an end before its act")?;
        same("the kind after the refused steps", &Shop::life(writer, deprecated.time()).await?, &Life::Deprecated { ends: months_after(deprecated.time(), 3)? })?;
        for (refusal, code) in [(EndRefusal::KindRetired, "JG1297"), (EndRefusal::KindDeprecated, "JG1298"), (EndRefusal::KindNotDeprecated, "JG1299"), (EndRefusal::KindEndPassed, "JG1292")] {
            same("the code of the refusal", Cause::Ended(refusal).code(), code)?;
        }
        shop.replays().await
    })
}
