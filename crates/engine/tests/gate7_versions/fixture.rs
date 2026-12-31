//! What the versions checks add to the scene: kinds of a chosen set of states, a chain of versions of one kind, a project replayed as
//! a wall of its own, a second business wall on the same database, and the nodes of a membership kind with their members.

use unit::records::Stateful;
use crate::common::{World, ok};
use crate::scene::{GROUP, Names, Scene, carry, started, text};
use base::id::Uuid;
use engine::command::{Command, Starting};
use engine::kind_rules::carried::Carried;
use engine::writer::Clock;
use node::fact::Ask;
use node::link::Beginning;
use record::start::Under;
use support::failure::Failure;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};

/// The name of the entity kind whose versions the checks move a wall through.
pub(crate) const STAGE: &str = "stage";
/// The name of the entity kind of the members of a node.
pub(crate) const MEMBER: &str = "member";

/// An entity kind of the states `states`: the first is its first state and each state moves to the next one.
pub(crate) fn staged(names: &Names, states: &[&str]) -> Result<Entity, Failure> {
    let first = states.first().ok_or_else(|| Failure::missing("first state of a kind", states))?;
    let mut entity = Entity::new(names.state, first, Sensitivity::NotSensitive, unit::access::Access::Open)?;
    for pair in states.windows(2) {
        let [from, to] = pair else { return Err(Failure::unequal("the states of a window", "two", pair)) };
        entity = entity.then(from, to)?;
    }
    Ok(entity)
}

/// Versions 1, 2, 3 and on of the kind `name`, one for each body, as the project would number them: no act is made.
pub(crate) fn versions_of<B: Body + Clone>(scene: &Scene, name: &str, bodies: &[B]) -> Result<Vec<Version<B>>, Failure> {
    let mut shelf = Shelf::<B>::of(scene.pwriter.wall());
    let mut versions = Vec::new();
    for body in bodies {
        let (next, version) = shelf.declared(name, body.clone())?;
        shelf = next;
        versions.push(version);
    }
    Ok(versions)
}

/// As `versions_of`, and the project declares each version in an act of its own, in order, sealed for the moves to it.
pub(crate) async fn declared_versions_of<B: Body + Clone>(scene: &Scene, name: &str, bodies: &[B]) -> Result<Vec<Version<B>>, Failure> {
    let versions = versions_of(scene, name, bodies)?;
    for version in &versions {
        scene.declare(version).await?;
    }
    Ok(versions)
}

/// The version at place `number`, counted from 1.
pub(crate) fn nth<B>(versions: &[Version<B>], number: usize) -> Result<&Version<B>, Failure> {
    number.checked_sub(1).and_then(|place| versions.get(place)).ok_or_else(|| Failure::missing("version of this number, from 1, among this many", &(number, versions.len())))
}

impl Scene {
    /// The act in which the project declares `version`.
    pub(crate) fn declaring<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, Failure> {
        carry(&self.project, &self.carried_declared(version)?)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), Failure> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, self.declaring(version)?, version, "the project declares a kind version").await
    }

    /// The project wall as the wall of a scene, so that its acts replay as a wall's do.
    pub(crate) fn of_project(&self) -> Scene {
        Scene { lane: self.lane.clone(), project: self.project.clone(), pwriter: self.pwriter.clone(), defines: self.defines.clone(), world: self.project.clone(), writer: self.pwriter.clone(), names: self.names.clone(), sealed: self.sealed.clone() }
    }

    /// A second business wall on the same database and the same project, its attributes declared, holding no kind.
    pub(crate) async fn sibling(&self) -> Result<Scene, Failure> {
        let mut world = World::generic();
        world.attribute = self.names.state;
        let writer = self.lane.found_under(&self.defines, &mut world, Clock::System).await?;
        let other = Scene { lane: self.lane.clone(), project: self.project.clone(), pwriter: self.pwriter.clone(), defines: self.defines.clone(), world, writer, names: self.names.clone(), sealed: self.sealed.clone() };
        ok(other.writer.apply(other.setup()?).await, "the second wall declares the attributes")?;
        Ok(other)
    }

    /// A unit of the kind version `version`, started in the first state and moved along `path`, applied.
    pub(crate) async fn stood(&self, version: &Version<Entity>, path: &[&str]) -> Result<Starting, Failure> {
        let first = path.first().ok_or_else(|| Failure::missing("first state of a path", path))?;
        let start = started(version)?.stating(text(self.names.state, first)?);
        ok(self.writer.apply(self.starts(&start)?).await, "a unit starts")?;
        for state in path.iter().skip(1) {
            ok(self.writer.apply(self.stepping(start.unit(), state)?).await, "a unit steps")?;
        }
        Ok(start)
    }

    /// Version 1 of the member kind, as `grouped` holds it.
    pub(crate) fn member_one(&self) -> Result<Version<Entity>, Failure> {
        Ok(Shelf::<Entity>::of(self.pwriter.wall()).declared(MEMBER, staged(&self.names, &["active", "idle"])?)?.1)
    }

    /// A member of a node, started in its first state under the member kind at version 1, applied.
    pub(crate) async fn member(&self) -> Result<Starting, Failure> {
        let start = started(&self.member_one()?)?.stating(text(self.names.state, "active")?);
        ok(self.writer.apply(self.starts(&start)?).await, "a member starts")?;
        Ok(start)
    }

    /// The act that begins a node of version `version` of the node kind, in the state open, of `members`; the node beside it.
    pub(crate) fn begins(&self, version: i64, members: &[&Starting]) -> Result<(Command, Beginning), Failure> {
        let command = self.world.command("begins a node", Vec::new())?;
        let (first, others) = members.split_first().ok_or_else(|| Failure::missing("first member, which begins a node", members))?;
        let mut node = Beginning::by(self.writer.wall(), command.transaction(), 0, *first, Under::of(GROUP, version)?)?;
        for other in others {
            node = node.with(*other);
        }
        node = node.stating(Ask::Fact { attribute: self.names.node_state, value: base::fact::FactValue::text("open")? });
        Ok((command.beginning(node.clone()), node))
    }

    /// A node of version `version` of the node kind begun by `members`, applied; its id.
    pub(crate) async fn begun(&self, version: i64, members: &[&Starting]) -> Result<Uuid, Failure> {
        let (command, node) = self.begins(version, members)?;
        ok(self.writer.apply(command).await, "a node begins")?;
        Ok(node.id())
    }
}

impl Scene {
    /// The versions of the kind `name` the acts of `writer` carried (a wall's founding act carries its first agent's kind besides).
    pub(crate) async fn carried_of(&self, writer: &engine::writer::Writer, name: &str) -> Result<Vec<Carried>, Failure> {
        let mut named = Vec::new();
        for each in self.carried_by(writer).await? {
            if each.row(Uuid::nil(), Uuid::nil()).name() == name {
                named.push(each);
            }
        }
        Ok(named)
    }
}

/// An entity kind whose `account` text fact is unique, compared by `comparison` (design.md 4.3; founder-rulings.md, 2026-11-29,
/// "B"): the fact the uniqueness checks of `i2` start units with, one value each.
pub(crate) fn accounted(names: &Names, comparison: unit::unique::Comparison) -> Result<Entity, Failure> {
    let entity = Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?.with(names.account, Sensitivity::NotSensitive)?;
    Ok(entity.unique_by(names.account, comparison)?)
}
