//! A wall two units of which break the next version of their kind, and the retry its checks share.

use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Command, Starting};
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Refused;
use engine::writer::Writer;
use fixture::carry::{Carrier as _, declares};
use fixture::lane::{Founded, Lane, found, lane_under};
use fixture::listing::{listing, stated};
pub(crate) use fixture::listing::stepping;
use fixture::outcome::{ok, refused};
use fixture::world::World;
use support::failure::{Failure, same};
use unit::records::Entity;
use unit::shelf::{Shelf, Version};

pub(crate) const MOVE: Cause = Cause::Kind(Rule::MoveBreaksUnit);

/// A wall that holds version 1 of "listing", with two units in sold, and version 2 its project declared, which drops sold.
pub(crate) struct Stuck {
    pub(crate) lane: Lane,
    pub(crate) founded: Founded,
    next: (Version<Entity>, Declaring),
    pub(crate) sold: Vec<Uuid>,
}

impl Stuck {
    pub(crate) async fn made() -> Result<Self, Failure> {
        let lane = lane_under(16, engine::keys::empty()).await?;
        let founded = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let project = founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &founded.world.wall))?;
        let state = founded.world.attribute;
        let (shelf, first) = Shelf::<Entity>::of(project.world.wall).declared("listing", listing(state, &[("open", "sold"), ("sold", "open")])?)?;
        let (_shelf, second) = shelf.declared("listing", listing(state, &[("open", "held")])?)?;
        let first_sealed = declares(&lane.walls, project, &first).await?;
        let second_sealed = declares(&lane.walls, project, &second).await?;
        ok(founded.writer.apply(founded.world.carries(&first, first_sealed)?).await, "the wall moves to version 1")?;
        let mut sold = Vec::new();
        for _each in 0_i32..2_i32 {
            let start = Starting::of_version(&first)?.stating(stated(state, "open")?);
            ok(founded.writer.apply(founded.world.starts(&start)?).await, "a listing starts")?;
            ok(founded.writer.apply(stepping(&founded.world, start.unit(), "sold")?).await, "a listing is sold")?;
            sold.push(start.unit());
        }
        sold.sort();
        Ok(Self { lane, founded, next: (second, second_sealed), sold })
    }

    /// A new command that moves the wall to version 2.
    pub(crate) fn moving(&self) -> Result<Command, Failure> {
        let (version, sealed) = &self.next;
        self.founded.world.carries(version, sealed.clone())
    }
}

/// The retry of `command` must give back the refusal `first` whole: its transaction, its time, its leaf, its cause and what it names.
pub(crate) async fn retried(writer: &Writer, command: &Command, first: &Refused, what: &str) -> Result<(), Failure> {
    let again = refused(writer.apply(command.clone()).await, &MOVE, what)?;
    same("the refusal a retry gives", &again, first).map_err(|failure| failure.within(what))
}
