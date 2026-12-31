//! The updates of a wall's kinds (design.md 4.7; founder, 2026-12-29: "A is correct but must show the rollback tag. every update must be
//! accompanied by tags and reasons"): each act that updates a kind reads back with its tag from the one closed set and the reason it was
//! signed with; a rollback declares the earlier version's body as the next version and the wall moves to it, with every version still in the
//! record; and a rollback that names a version its body is not is refused. Each check runs on a database of its own on the server
//! `DATABASE_URL` names; no assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use base::id::Uuid;
use base::time::{MICROS_PER_SECOND, months_after};
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::carried::{Carried, Restores};
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::ending::{EndStep, KindEnd};
use engine::kind_rules::kinds::{Held, HeldKind, Life};
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::updates::{Changes, UpdateReason, UpdateTag, Updated};
use engine::outcome::{Applied, Outcome};
use engine::recorded::{Entry, Record};
use engine::writer::Writer;
use fixture::carry::{Carrier as _, carry, declares};
use fixture::lane::{Founded, Lane, found, lane};
use fixture::listing::{listing, stated};
use fixture::outcome::{applied, ok, refused, run};
use fixture::world::World;
use seal::publish::Publication;
use support::failure::{Failure, none, same};
use support::project::sealer_of;
use unit::records::Entity;
use unit::shelf::{Shelf, Version};

/// The kind the checks update.
const LISTING: &str = "listing";

/// The reason every act that carries a version through the shared fixture is signed with (`fixture::carry::carry`).
const CARRIED: &str = "carries a kind version";

/// One update as the record shows it.
#[derive(Debug, PartialEq, Eq)]
struct Shown {
    tag: UpdateTag,
    changes: Changes,
    reason: String,
}

/// A wall that moved to version 1 and then to version 2 of "listing", with one listing, and the project's sealed acts that declared them.
struct Shop {
    lane: Lane,
    founded: Founded,
    versions: [Version<Entity>; 2],
    sealed: [Declaring; 2],
    unit: Uuid,
}

/// `version` as the engine holds it.
fn held(version: &Version<Entity>) -> Result<Held, Failure> {
    Ok(Held::stored(version.class().number(), version.name(), version.version(), &version.encoded())?)
}

/// `command` stating the facts of `carried`.
fn stating(mut command: Command, carried: &Carried) -> Result<Command, Failure> {
    for fact in carried.facts()? {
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
        let (shelf, first) = Shelf::<Entity>::of(project.world.wall).declared(LISTING, listing(state, &[("open", "sold")])?)?;
        let (_shelf, second) = shelf.declared(LISTING, listing(state, &[("open", "sold"), ("sold", "open")])?)?;
        let sealed = [declares(&lane.walls, project, &first).await?, declares(&lane.walls, project, &second).await?];
        ok(founded.writer.apply(founded.world.carries(&first, sealed[0].clone())?).await, "the wall moves to version 1")?;
        let start = Starting::of_version(&first)?.stating(stated(state, "open")?);
        ok(founded.writer.apply(founded.world.starts(&start)?).await, "a listing starts")?;
        // The move to version 2 brings the listing with it: a move with a data step.
        let step = Changing::new(start.unit()).stating(stated(state, "sold")?);
        ok(founded.writer.apply(founded.world.carries(&second, sealed[1].clone())?.changing(step)).await, "the wall moves to version 2")?;
        Ok(Self { lane, founded, versions: [first, second], sealed, unit: start.unit() })
    }

    fn project(&self) -> Result<&Founded, Failure> {
        self.founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &self.founded.world.wall))
    }

    /// The project's declaration of version 1's body as version 3, naming `restored` by the sealed act `declaring`, for `reason`.
    fn redeclares(&self, restored: &Held, declaring: &Declaring, reason: &str) -> Result<Command, Failure> {
        let project = self.project()?;
        let carried = Carried::redeclared(project.world.wall, restored, 3, declaring.clone(), &project.world.standing()?)?;
        stating(project.world.command(reason, Vec::new())?, &carried)
    }

    /// Version 1's body declared as version 3 by the project, for `reason`: the sealed act.
    async fn redeclared(&self, reason: &str) -> Result<Declaring, Failure> {
        let project = self.project()?;
        let done = applied(project.writer.apply(self.redeclares(&held(&self.versions[0])?, &self.sealed[0], reason)?).await, reason)?;
        support::declared_by(&self.lane.walls, &project.writer, done.transaction(), &sealer_of(project.writer.wall())).await
    }

    /// The wall's move to version 3, which restores the version `restored`, carrying the act `declaring`, for `reason`.
    fn moves_back(&self, restored: i64, declaring: &Declaring, reason: &str) -> Result<Command, Failure> {
        let (world, project) = (&self.founded.world, self.project()?);
        let first = &self.versions[0];
        let third = Held::stored(first.class().number(), first.name(), 3, &first.encoded())?;
        stating(world.command(reason, Vec::new())?, &Carried::moved_back(project.world.wall, third, restored, declaring.clone(), &world.standing()?)?)
    }

    /// The act that takes the step `step` of the end of "listing", for `reason`, applied.
    async fn ends(&self, step: EndStep, reason: &str) -> Result<Applied, Failure> {
        let mut command = self.founded.world.command(reason, Vec::new())?;
        for fact in KindEnd::of(LISTING, step).facts()? {
            command = command.action_stating(fact);
        }
        applied(self.founded.writer.apply(command).await, reason)
    }

    /// Every update of "listing" the record of the wall `writer` serves holds, in the wall's order, applied or refused.
    async fn updates(&self, writer: &Writer) -> Result<Vec<Shown>, Failure> {
        let record = Record::read(&self.lane.walls, writer).await?;
        let mut shown = Vec::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(..) => {}
                Entry::Repeat(..) => continue,
            }
            let Updated::Read(updates) = act.updates(writer.wall()).map_err(engine::refusal::Refusal::from)? else {
                return Err(Failure::missing("updates of an act that read back", act));
            };
            shown.extend(updates.iter().filter(|update| update.kind() == LISTING).map(|update| Shown { tag: update.tag().clone(), changes: update.changes().clone(), reason: update.reason().text().to_owned() }));
        }
        Ok(shown)
    }

    /// The seal of the wall `writer` serves finds nothing wrong.
    async fn verifies(&self, writer: &Writer) -> Result<(), Failure> {
        none("what the seal finds", self.lane.walls.verify(writer, &Publication::Nothing).await?.findings())
    }
}

/// `tag` of `version`, restoring `restored`, for `reason`.
fn version(tag: UpdateTag, version: i64, restored: Restores, reason: &str) -> Shown {
    Shown { tag, changes: Changes::Version(version, restored), reason: reason.to_owned() }
}

#[test]
fn audited_a_rollback_declares_the_earlier_body_as_the_next_version_and_both_acts_show_the_tag_and_the_reason() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let (writer, project) = (&shop.founded.writer, shop.project()?);
        // Version 1's body names no step from sold, so the listing goes back to open first, under version 2.
        ok(writer.apply(fixture::listing::stepping(&shop.founded.world, shop.unit, "open")?).await, "the listing opens again")?;
        let sealed = shop.redeclared("version 2 breaks the shop").await?;
        ok(writer.apply(shop.moves_back(1, &sealed, "version 2 breaks the shop")?).await, "the wall moves to version 3")?;
        let kinds = writer.kinds().await?;
        let now = kinds.in_force(LISTING).ok_or_else(|| Failure::missing("listing in force", &kinds))?;
        same("the version in force and its body", &(now.version(), now.encoded()), &(3, shop.versions[0].encoded()))?;
        let rolled = || version(UpdateTag::Rollback, 3, Restores::Version(1), "version 2 breaks the shop");
        let declared = vec![version(UpdateTag::Declared, 1, Restores::Nothing, "the project declares a kind"), version(UpdateTag::Declared, 2, Restores::Nothing, "the project declares a kind"), rolled()];
        same("the project's updates, every version among them", &shop.updates(&project.writer).await?, &declared)?;
        let moved = vec![version(UpdateTag::Moved, 1, Restores::Nothing, CARRIED), version(UpdateTag::DataStep, 2, Restores::Nothing, CARRIED), rolled()];
        same("the wall's updates, every version among them", &shop.updates(writer).await?, &moved)?;
        shop.verifies(writer).await?;
        shop.verifies(&project.writer).await?;
        let second = shop.lane.sharing().await?;
        let record = Record::read(&shop.lane.walls, writer).await?;
        none("what the determinism check finds", &Box::pin(record.check(&second.walls)).await?)
    })
}

#[test]
fn enforced_a_rollback_is_held_to_the_version_it_names_and_no_wall_moves_back() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let (world, writer, project) = (&shop.founded.world, &shop.founded.writer, shop.project()?);
        let another = Cause::Kind(Rule::DeclaringActNotTheVersion);
        // Version 1's body under the act that declared version 2, and under version 2's number.
        let act = refused(project.writer.apply(shop.redeclares(&held(&shop.versions[0])?, &shop.sealed[1], "names another act")?).await, &another, "a rollback with another version's act")?;
        let first = &shop.versions[0];
        let misnamed = Held::stored(first.class().number(), first.name(), 2, &first.encoded())?;
        // The same agent, operation and cause with no applied act between: one refusal, and this ask its repeat (founder-rulings.md, 2026-11-14b, A).
        match project.writer.apply(shop.redeclares(&misnamed, &shop.sealed[0], "names another version")?).await {
            Ok(Outcome::Repeated(done)) => same("the repeat's cause and the refusal it repeats", &(done.cause(), done.first()), &(another.clone(), act.transaction()))?,
            other => return Err(Failure::unrefused(&another, &other).within("a rollback that names another version")),
        }
        // The move names the version its declaring act restores, and no other.
        let sealed = shop.redeclared("version 2 breaks the shop").await?;
        let _moved = refused(writer.apply(shop.moves_back(2, &sealed, "restores another version")?).await, &another, "a move that restores another version than its act")?;
        // The version before is never moved to again under its own number.
        let back = carry(world, &Carried::moved(project.world.wall, first, shop.sealed[0].clone(), &world.standing()?)?)?;
        let _back = refused(writer.apply(back).await, &Cause::Kind(Rule::VersionRepeated), "the wall moves back to version 1")?;
        let kinds = writer.kinds().await?;
        same("the version in force after the refused acts", &kinds.in_force(LISTING).map(HeldKind::version), &Some(2))
    })
}

#[test]
fn correct_each_step_of_a_kinds_end_shows_its_tag_and_a_retirement_the_reason_of_the_step_that_set_its_end() -> Result<(), Failure> {
    run(async {
        let shop = Box::pin(Shop::made()).await?;
        let writer = &shop.founded.writer;
        let _deprecated = shop.ends(EndStep::Deprecated, "the listing is not used").await?;
        let _kept = shop.ends(EndStep::Kept, "the listing is used after all").await?;
        let again = shop.ends(EndStep::Deprecated, "the listing goes with the spring release").await?;
        let ends = months_after(again.time(), 1)?;
        let _moved = shop.ends(EndStep::EndsAt(ends), "the spring release is early").await?;
        let step = |tag: UpdateTag, ends: Option<i64>, reason: &str| Shown { tag, changes: Changes::End(ends), reason: reason.to_owned() };
        let shown = shop.updates(writer).await?;
        let want = [
            step(UpdateTag::Deprecated, None, "the listing is not used"),
            step(UpdateTag::Kept, None, "the listing is used after all"),
            step(UpdateTag::Deprecated, None, "the listing goes with the spring release"),
            step(UpdateTag::EndMoved, Some(ends), "the spring release is early"),
        ];
        // The two moves of the shop come first.
        same("the steps after the two moves", &shown.get(2..), &Some(want.as_slice()))?;
        let record = Record::read(&shop.lane.walls, writer).await?;
        let last = record.acts().last().ok_or_else(|| Failure::missing("act of the wall", &shown))?;
        let Updated::Read(updates) = last.updates(writer.wall()).map_err(engine::refusal::Refusal::from)? else {
            return Err(Failure::missing("updates of the last act", last));
        };
        let kinds = writer.kinds().await?;
        let before = ends.checked_sub(MICROS_PER_SECOND).ok_or_else(|| Failure::overflow("a second before the end"))?;
        let retired = |at: i64| updates.first().and_then(|update| update.retired(&kinds.life(LISTING, at))).map(|update| (update.tag().clone(), update.changes().clone(), update.reason().clone()));
        same("the kind before its end", &retired(before), &None)?;
        same("the kind at its end", &retired(ends), &Some((UpdateTag::Retired, Changes::End(Some(ends)), UpdateReason::Stated(String::from("the spring release is early")))))?;
        same("where the kind stands at its end", &kinds.life(LISTING, ends), &Life::Retired { at: ends })
    })
}

/// A deploy that states no reason is its own case, which reads back from the text its acts are signed with and from no other text; a blank
/// reason is refused by the one rule of a reason.
#[test]
fn compatible_a_reason_not_stated_is_its_own_case_and_a_blank_one_is_refused() -> Result<(), Failure> {
    let stated = UpdateReason::stated("the spring release")?;
    same("a stated reason read back", &UpdateReason::recorded(stated.text()), &stated)?;
    same("the words of a stated reason", &stated.words(), &Some("the spring release"))?;
    same("a reason not stated read back", &UpdateReason::recorded(UpdateReason::Unstated.text()), &UpdateReason::Unstated)?;
    same("the words of a reason not stated", &UpdateReason::Unstated.words(), &None)?;
    match UpdateReason::stated("  ") {
        Err(transaction::refusal::Refusal::ReasonBlank) => Ok(()),
        other => Err(Failure::unequal("a blank reason", &transaction::refusal::Refusal::ReasonBlank, &other)),
    }
}

/// The words of the tags are the closed set, each its own.
#[test]
fn ssot_each_tag_has_one_word() -> Result<(), Failure> {
    let words = [UpdateTag::Declared, UpdateTag::Moved, UpdateTag::DataStep, UpdateTag::Deprecated, UpdateTag::EndMoved, UpdateTag::Retired, UpdateTag::Kept, UpdateTag::Rollback].map(|tag| tag.word());
    same("the words of the tags", &words, &["declared", "moved", "data_step", "deprecated", "end_moved", "retired", "kept", "rollback"])
}
