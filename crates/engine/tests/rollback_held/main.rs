//! A rollback is held to the version it names on each wall that takes a part of it (design.md 4.7: "A wall never moves back"): the project's
//! declaration names the version its body was first declared by, the wall's move names the version its declaring act restores, and a move to
//! the earlier number itself is refused. Each check runs on a database of its own on the server `DATABASE_URL` names; no assert macro
//! (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use engine::cause::Cause;
use engine::command::Command;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::kinds::{Held, HeldKind};
use engine::kind_rules::refusal::Rule;
use fixture::carry::{Carrier as _, carry, declares};
use fixture::lane::{Founded, found, lane};
use fixture::listing::listing;
use fixture::outcome::{applied, ok, refused, run};
use fixture::world::World;
use support::failure::{Failure, same};
use support::project::sealer_of;
use unit::records::Entity;
use unit::shelf::{Shelf, Version};

/// `version`'s body under the number `number`.
fn numbered(version: &Version<Entity>, number: i64) -> Result<Held, Failure> {
    Ok(Held::stored(version.class().number(), version.name(), number, &version.encoded())?)
}

/// The project's declaration of `earlier`'s body as version 3, carrying `declaring`.
fn redeclares(project: &Founded, earlier: &Held, declaring: &Declaring) -> Result<Command, Failure> {
    carry(&project.world, &Carried::redeclared(project.world.wall, earlier, 3, declaring.clone(), &project.world.standing()?)?)
}

#[test]
fn enforced_a_rollback_names_the_version_its_body_is_and_no_wall_moves_to_an_earlier_number() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let founded = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let (world, writer) = (&founded.world, &founded.writer);
        let project = founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &world.wall))?;
        let (shelf, first) = Shelf::<Entity>::of(project.world.wall).declared("listing", listing(world.attribute, &[("open", "sold")])?)?;
        let (_shelf, second) = shelf.declared("listing", listing(world.attribute, &[("open", "sold"), ("sold", "open")])?)?;
        let (one, two) = (declares(&lane.walls, project, &first).await?, declares(&lane.walls, project, &second).await?);
        ok(writer.apply(world.carries(&first, one.clone())?).await, "the wall moves to version 1")?;
        ok(writer.apply(world.carries(&second, two)?).await, "the wall moves to version 2")?;
        let another = Cause::Kind(Rule::DeclaringActNotTheVersion);
        // Version 1's body and act under the number of version 2: the act carried did not declare the version named.
        let _named = refused(project.writer.apply(redeclares(project, &numbered(&first, 2)?, &one)?).await, &another, "a declaration that names another version")?;
        let declared = applied(project.writer.apply(redeclares(project, &numbered(&first, 1)?, &one)?).await, "version 1's body declared as version 3")?;
        let sealed = support::declared_by(&lane.walls, &project.writer, declared.transaction(), &sealer_of(project.writer.wall())).await?;
        let back = |restored: i64| -> Result<Command, Failure> { carry(world, &Carried::moved_back(project.world.wall, numbered(&first, 3)?, restored, sealed.clone(), &world.standing()?)?) };
        let _moved = refused(writer.apply(back(2)?).await, &another, "a move that restores another version than its act")?;
        let _back = refused(writer.apply(world.carries(&first, one)?).await, &Cause::Kind(Rule::VersionRepeated), "the wall moves back to version 1")?;
        same("the version in force after the refused acts", &writer.kinds().await?.in_force("listing").map(HeldKind::version), &Some(2))?;
        ok(writer.apply(back(1)?).await, "the wall moves to version 3, which restores version 1")?;
        same("the version in force after the rollback", &writer.kinds().await?.in_force("listing").map(HeldKind::version), &Some(3))
    })
}
