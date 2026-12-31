//! A project that declares the kinds of a booking and a class and the operations that open a class and book into it, and a wall that
//! moves to them.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::command::{Command, Declare};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::grant::Call;
use engine::writer::{Clock, Writer};
use fixture::ProjectWall;
use fixture::carry::carry;
use fixture::lane::{Lane, lane, rows};
use fixture::outcome::{applied, ok};
use fixture::sealed::Sealed;
use fixture::world::World;
use node::change::Change;
use operators::rule::{Filter, Holder, Operand, Operator, Rule};
use support::failure::Failure;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Bound, Operation, ParameterType};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf};

/// The kind of a booking: every booking is "confirmed".
pub(crate) const BOOKING: &str = "booking";
/// The kind of a class: a node of bookings that holds at most as many confirmed ones as its own `spots`.
pub(crate) const CLASS: &str = "class";

/// A project wall and a business wall on one database.
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    /// The attribute of a class's spots.
    spots: Uuid,
    project: World,
    pwriter: Writer,
    defines: ProjectWall,
    sealed: Sealed,
}

impl Scene {
    /// A wall that holds the two kinds and the operations: `open` starts a booking and begins a class with it, of the spots given; `book`
    /// starts a booking and joins it into the class handed in; `book beside` does the same with a node parameter typed by the kind of a
    /// booking, which is no membership kind.
    pub(crate) async fn classes() -> Result<Self, Failure> {
        let lane = lane().await?;
        let spots = id::issue();
        let mut world = World::generic();
        let mut projected = world.project_world();
        projected.founded_with = vec![Self::counted(spots)?];
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let scene = Self { lane, world, writer, spots, project, pwriter, defines, sealed: Sealed::new() };
        let declaring = scene.world.bootstrap()?.declaring(Declare::Fact(Self::counted(spots)?));
        ok(scene.writer.apply(declaring).await, "the wall declares what the kinds name")?;
        let state = scene.world.attribute;
        scene.hold(BOOKING, Entity::new(state, "confirmed", Sensitivity::NotSensitive, Access::Open)?).await?;
        scene.hold(CLASS, Self::class(state, spots)?).await?;
        let opened = [("opened", ParameterType::Fact(FactType::Text)), ("spots", ParameterType::Fact(FactType::Number))];
        let first = vec![Bound::start("booking", BOOKING, &[])?, Bound::join(CLASS, "booking", &[], &[(state, "opened"), (spots, "spots")])?];
        scene.hold("open", Operation::declared(&opened, Primitive::Join, first, &[])?).await?;
        scene.hold("book", Self::booking(CLASS)?).await?;
        scene.hold("book beside", Self::booking(BOOKING)?).await?;
        Ok(scene)
    }

    /// The declaration of the spots, a number.
    fn counted(spots: Uuid) -> Result<FactDeclaration, Failure> {
        Ok(FactDeclaration::parse(&spots.to_string(), &StatedLimits::number(0, 1_000))?)
    }

    /// The class kind, whose one rule holds the count of its confirmed bookings to its own spots.
    fn class(state: Uuid, spots: Uuid) -> Result<Membership, Failure> {
        let confirmed = Filter::all().of_kind(BOOKING)?.in_state("confirmed")?;
        let within = Rule::declared(Operand::Count(confirmed), Operator::LessThanOrEqual, Operand::Fact { holder: Holder::Node, attribute: spots, fact_type: FactType::Number })?;
        let stating = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["confirmed"], Direction::Flat)?;
        let stating = stating.fact(spots, Sensitivity::NotSensitive)?.rule("open", "confirmed", Count::any(), Count::any())?;
        Ok(stating.ruled(within)?.declared()?.of_member_kinds(&[BOOKING])?)
    }

    /// The operation that starts a booking and joins it into the unit handed in as `class`, of the kind `node`.
    fn booking(node: &str) -> Result<Operation, Failure> {
        let steps = vec![Bound::start("booking", BOOKING, &[])?, Bound::join_into("class", "booking", &[])?];
        Ok(Operation::declared(&[("class", ParameterType::Unit(String::from(node)))], Primitive::Join, steps, &[])?)
    }

    /// The proof that declarations stand for the state and the spots.
    fn covers(&self) -> Result<Vec<FactDeclaration>, Failure> {
        Ok(vec![FactDeclaration::parse(&self.world.attribute.to_string(), &World::any_text())?, Self::counted(self.spots)?])
    }

    /// The project declares version 1 of `name`, then the wall moves to it.
    async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<(), Failure> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body)?;
        let declaring = carry(&self.project, &self.defines.defines(&version, &self.covers()?)?)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, declaring, &version, "the project declares a kind").await?;
        let moved = self.defines.moved(&version, self.sealed.of(&version)?, &self.covers()?)?;
        ok(self.writer.apply(carry(&self.world, &moved)?).await, "the wall moves to a kind")
    }

    /// The class the wall opens with `spots` spots, one booking in it.
    pub(crate) async fn opens(&self, spots: i64) -> Result<Uuid, Failure> {
        let arguments = [("opened", FactValue::text("open")?), ("spots", FactValue::number(spots))];
        let call: Command = Call::new(self.world.received()?, String::from("opens a class"), "open", 1, Primitive::Join, &arguments)?.into();
        let done = applied(self.writer.apply(call).await, "a class opened")?;
        let joined = self.changes(done.transaction()).await?;
        joined.first().map(Change::node).ok_or_else(|| Failure::missing("the join that began the class", &joined))
    }

    /// The call of `operation` that hands in `class`.
    pub(crate) fn books(&self, operation: &str, class: Uuid) -> Result<Command, Failure> {
        Ok(Call::handing(self.world.received()?, String::from("books a class"), operation, 1, Primitive::Join, &[], &[("class", class)])?.into())
    }

    /// The membership rows of the transaction `tx`, read back.
    pub(crate) async fn changes(&self, tx: Uuid) -> Result<Vec<Change<Read>>, Failure> {
        let held: Vec<Change<Read>> = rows(&self.lane.walls, &self.writer, store::node::change::Column::Table).await?;
        Ok(held.into_iter().filter(|change| change.transaction() == tx).collect())
    }
}
