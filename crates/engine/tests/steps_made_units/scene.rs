//! A project that declares the kind of a booking and the operations that start one and change it, and a wall that moves to them.

use crate::GRANT;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::command::{Command, Declare};
use engine::declaration::fact::FactDeclaration;
use engine::grant::Call;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use fixture::ProjectWall;
use fixture::carry::carry;
use fixture::lane::{Lane, lane, rows};
use fixture::outcome::ok;
use fixture::sealed::Sealed;
use fixture::world::World;
use record::fact::{FactRow, Stance};
use seal::publish::Publication;
use std::sync::Mutex;
use support::failure::Failure;
use unit::access::Access;
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Body, Shelf};

/// The kind of a booking: it starts "requested" and moves to "confirmed" and nowhere else; it describes a note.
pub(crate) const BOOKING: &str = "booking";

/// A project wall and a business wall on one database.
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    /// The attribute of a booking's note.
    pub(crate) note: Uuid,
    /// An attribute the wall declares and the kind of a booking does not describe.
    stray: Uuid,
    project: World,
    pwriter: Writer,
    defines: ProjectWall,
    sealed: Sealed,
    /// The commands the wall ran since its founding, each with what came of it.
    ran: Mutex<Vec<(Command, Outcome)>>,
}

impl Scene {
    /// A wall that holds the kind of a booking and, each with the parameters `note` and `to`, the operations: `book` starts a booking
    /// and states its state as `to`; `book stray` states also an attribute the kind does not describe; `unbook` takes back the state;
    /// `book twice` states the state in two steps; `book unnoted` states the state and takes back the note the start stated.
    pub(crate) async fn booking() -> Result<Self, Failure> {
        let lane = lane().await?;
        let (note, stray) = (id::issue(), id::issue());
        let mut world = World::generic();
        let mut projected = world.project_world();
        projected.founded_with = Self::noted(note, stray)?;
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let scene = Self { lane, world, writer, note, stray, project, pwriter, defines, sealed: Sealed::new(), ran: Mutex::new(Vec::new()) };
        let mut declaring = scene.world.bootstrap()?;
        for fact in Self::noted(note, stray)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        scene.does(declaring.into(), "the wall declares what the kinds name").await?;
        let state = scene.world.attribute;
        let booking = Entity::new(state, "requested", Sensitivity::NotSensitive, Access::Open)?.then("requested", "confirmed")?.with(note, Sensitivity::NotSensitive)?;
        scene.hold(BOOKING, booking).await?;
        let states = || Bound::state("booking", &[(state, "to")]);
        scene.hold("book", Self::starting(note, vec![states()?])?).await?;
        scene.hold("book stray", Self::starting(note, vec![states()?, Bound::state("booking", &[(stray, "note")])?])?).await?;
        scene.hold("unbook", Self::starting(note, vec![Bound::retract("booking", &[(state, "to")])?])?).await?;
        scene.hold("book twice", Self::starting(note, vec![states()?, states()?])?).await?;
        scene.hold("book unnoted", Self::starting(note, vec![states()?, Bound::retract("booking", &[(note, "note")])?])?).await?;
        Ok(scene)
    }

    /// The declarations of the two attributes, each any text.
    fn noted(note: Uuid, stray: Uuid) -> Result<Vec<FactDeclaration>, Failure> {
        [note, stray].iter().map(|attribute| Ok(FactDeclaration::parse(&attribute.to_string(), &World::any_text())?)).collect()
    }

    /// The operation that starts a booking stating its note, then runs `later`.
    fn starting(note: Uuid, later: Vec<Bound>) -> Result<Operation, Failure> {
        let mut steps = vec![Bound::start("booking", BOOKING, &[(note, "note")])?];
        steps.extend(later);
        let text = || ParameterType::Fact(FactType::Text);
        Ok(Operation::declared(&[("note", text()), ("to", text())], GRANT, steps, &[])?)
    }

    /// The proof that declarations stand for the state and the two attributes.
    fn covers(&self) -> Result<Vec<FactDeclaration>, Failure> {
        let mut all = vec![FactDeclaration::parse(&self.world.attribute.to_string(), &World::any_text())?];
        all.extend(Self::noted(self.note, self.stray)?);
        Ok(all)
    }

    /// The project declares version 1 of `name`, then the wall moves to it.
    async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<(), Failure> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body)?;
        let declaring = carry(&self.project, &self.defines.defines(&version, &self.covers()?)?)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, declaring, &version, "the project declares a kind").await?;
        let moved = self.defines.moved(&version, self.sealed.of(&version)?, &self.covers()?)?;
        self.does(carry(&self.world, &moved)?, "the wall moves to a kind").await
    }

    /// The wall runs `command`, applied.
    async fn does(&self, command: Command, what: &str) -> Result<(), Failure> {
        ok(Ok(self.runs(command).await?), what)
    }

    /// What came of `command`, run on the wall and kept.
    pub(crate) async fn runs(&self, command: Command) -> Result<Outcome, Failure> {
        let outcome = self.writer.apply(command.clone()).await?;
        self.ran.lock()?.push((command, outcome.clone()));
        Ok(outcome)
    }

    /// The commands kept, in order, and what came of the founding act and of each.
    pub(crate) fn ran(&self) -> Result<(Vec<Command>, Vec<Outcome>), Failure> {
        let mut outcomes = vec![self.world.founded()?];
        let mut commands = Vec::new();
        for (command, outcome) in self.ran.lock()?.iter() {
            commands.push(command.clone());
            outcomes.push(outcome.clone());
        }
        Ok((commands, outcomes))
    }

    /// The call of `operation`, its note "a note" and its state `to`.
    pub(crate) fn books(&self, operation: &str, to: &str) -> Result<Command, Failure> {
        let arguments = [("note", FactValue::text("a note")?), ("to", FactValue::text(to)?)];
        Ok(Call::new(self.world.received()?, String::from("books a class"), operation, 1, GRANT, &arguments)?.into())
    }

    /// The facts `unit` asserts, read back, in the order of their attributes: one row an attribute, or the row is there twice.
    pub(crate) async fn asserted(&self, unit: Uuid) -> Result<Vec<(Uuid, FactValue)>, Failure> {
        let held: Vec<FactRow<Read>> = rows(&self.lane.walls, &self.writer, store::record::fact::FactColumn::Table).await?;
        let mut stated: Vec<(Uuid, FactValue)> = held.iter().filter(|row| row.unit() == unit && row.stance() == Stance::Assert).map(|row| (row.attribute(), row.value().clone())).collect();
        stated.sort_by_key(|(attribute, _value)| *attribute);
        Ok(stated)
    }

    /// The findings of the seal's verification of the wall.
    pub(crate) async fn findings(&self) -> Result<usize, Failure> {
        Ok(self.lane.walls.verify(&self.writer, &Publication::Nothing).await?.findings().len())
    }
}
