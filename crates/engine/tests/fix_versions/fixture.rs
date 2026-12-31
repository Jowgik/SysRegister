//! What the versions checks add to the scene: kinds of a chosen set of states, a chain of versions of one kind, a project replayed as
//! a wall of its own, a second business wall on the same database, and the nodes of a membership kind with their members.

use unit::records::Stateful;
use crate::common::ok;
use crate::scene::{GROUP, Names, Scene, started, text};
use base::id::Uuid;
use engine::command::{Command, Starting};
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
        let [from, to] = pair else { return Err(Failure::unequal("the states of a window", &2, &pair.len())) };
        entity = entity.then(from, to)?;
    }
    Ok(entity)
}

/// Versions 1, 2, 3 and on of the kind `name`, one for each body, as the project numbers them: the project declares each in an act of
/// its own, in order, and the act is sealed for the moves to it.
pub(crate) async fn versions_of<B: Body + Clone>(scene: &Scene, name: &str, bodies: &[B]) -> Result<Vec<Version<B>>, Failure> {
    let mut shelf = Shelf::<B>::of(scene.pwriter.wall());
    let mut versions = Vec::new();
    for body in bodies {
        let (next, version) = shelf.declared(name, body.clone())?;
        shelf = next;
        scene.declare(&version).await?;
        versions.push(version);
    }
    Ok(versions)
}

/// The version at place `number`, counted from 1.
pub(crate) fn nth<B>(versions: &[Version<B>], number: usize) -> Result<&Version<B>, Failure> {
    number.checked_sub(1).and_then(|place| versions.get(place)).ok_or_else(|| Failure::missing("version of this number, counted from 1,", &number))
}

impl Scene {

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

    /// A member of a node, started in its first state under `member`, the member kind at version 1, applied.
    pub(crate) async fn member(&self, member: &Version<Entity>) -> Result<Starting, Failure> {
        let start = started(member)?.stating(text(self.names.state, "active")?);
        ok(self.writer.apply(self.starts(&start)?).await, "a member starts")?;
        Ok(start)
    }

    /// The act that begins a node of version `version` of the node kind, in the state open, of `members`; the node beside it.
    pub(crate) fn begins(&self, version: i64, members: &[&Starting]) -> Result<(Command, Beginning), Failure> {
        let command = self.world.command("begins a node", Vec::new())?;
        let (first, others) = members.split_first().ok_or_else(|| Failure::missing("first member, by which a node is begun,", members))?;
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
}
