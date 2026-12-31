//! A project that declares operation kinds and a wall that moves to them, every command the wall ran kept for its replay.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::refusal::Refusal as EngineRefusal;
use engine::writer::{Clock, Writer};
use fixture::ProjectWall;
use fixture::carry::carry;
use fixture::lane::{Lane, lane};
use fixture::outcome::{applied, ok};
use fixture::sealed::Sealed;
use fixture::world::{AGENT, World};
use operators::rule::{Operand, Operator, Rule as Guard};
use operators::value::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;
use support::failure::Failure;
use unit::operations::{Action, Arguments, Bound, Item, Nested, Once, Operation, Parameter, ParameterType, Step};
use unit::shelf::{Body, Shelf, Version};

fn text() -> ParameterType {
    ParameterType::Fact(FactType::Text)
}

/// The kind called: it starts one unit of the agent kind stating its one parameter `title`.
pub(crate) fn one(attribute: Uuid) -> Result<Operation, Failure> {
    Ok(Operation::declared(&[("title", text())], Primitive::Start, vec![Bound::start("made", AGENT, &[(attribute, "title")])?], &[])?)
}

/// The kind called, which may run only before the time `before`.
pub(crate) fn once_before(attribute: Uuid, before: i64) -> Result<Operation, Failure> {
    let guard = Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact)?))?;
    Ok(one(attribute)?.timed(guard)?)
}

/// A kind that asks one argument more than `one`: a unit whose fact it states.
pub(crate) fn noted(attribute: Uuid) -> Result<Operation, Failure> {
    let steps = vec![Bound::start("made", AGENT, &[(attribute, "title")])?, Bound::state("on", &[(attribute, "title")])?];
    Ok(Operation::declared(&[("title", text()), ("on", ParameterType::Unit(String::from(AGENT)))], Primitive::Start, steps, &[])?)
}

/// A kind that calls `callee` with its own `title` and does nothing else.
pub(crate) fn passing(callee: &str) -> Result<Operation, Failure> {
    let call = Action::Call(Nested::of(callee, &[("title", "title")])?);
    Ok(Operation::varying(&[("title", Parameter::Required(text()))], Primitive::Start, vec![Step::Once(Once::Always(call))], &[])?)
}

/// The kind that calls: `callee` once for each item of `lines`, with the item's title, and, when the unit `on` is given, the tag stated
/// of it. Its grant is Start.
pub(crate) fn lines(callee: &str, attribute: Uuid) -> Result<Operation, Failure> {
    let call = Action::Call(Nested::of(callee, &[("title", "title")])?);
    let parameters = [
        ("lines", Parameter::List(BTreeMap::from([(String::from("title"), text())]))),
        ("tag", Parameter::Required(text())),
        ("on", Parameter::Optional(ParameterType::Unit(String::from(AGENT)))),
    ];
    let tag = Once::when("on", Action::Primitive(Bound::state("on", &[(attribute, "tag")])?))?;
    Ok(Operation::varying(&parameters, Primitive::Start, vec![Step::each("lines", vec![Once::Always(call)])?, Step::Once(tag)], &[])?)
}

/// A project wall and a business wall on one database.
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    project: World,
    pwriter: Writer,
    defines: ProjectWall,
    sealed: Sealed,
    /// The commands the wall ran since its founding, each with what came of it.
    ran: Mutex<Vec<(Command, Outcome)>>,
}

impl Scene {
    /// A project and a wall under it, founded; the wall has declared its measure and holds the agent kind alone.
    pub(crate) async fn bare() -> Result<Self, Failure> {
        let lane = lane().await?;
        let mut world = World::describing();
        let mut seed = World::describing();
        seed.attribute = world.attribute;
        let (project, pwriter, defines) = lane.found_project(seed, Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let scene = Self { lane, world, writer, project, pwriter, defines, sealed: Sealed::new(), ran: Mutex::new(Vec::new()) };
        scene.runs(scene.world.bootstrap()?.into(), "the wall declares its measure").await?;
        Ok(scene)
    }

    /// A scene whose wall holds `one` and `lines`, which calls it.
    pub(crate) async fn holding() -> Result<Self, Failure> {
        let scene = Self::bare().await?;
        let attribute = scene.world.attribute;
        scene.hold("one", one(attribute)?).await?;
        scene.hold("lines", lines("one", attribute)?).await?;
        Ok(scene)
    }

    /// The wall runs `command`, applied, and the scene keeps it.
    async fn runs(&self, command: Command, what: &str) -> Result<(), Failure> {
        let outcome = self.writer.apply(command.clone()).await?;
        ok(Ok(outcome.clone()), what)?;
        self.ran.lock()?.push((command, outcome));
        Ok(())
    }

    /// The commands the scene's own making ran on the wall, in order.
    pub(crate) fn commands(&self) -> Result<Vec<Command>, Failure> {
        Ok(self.ran.lock()?.iter().map(|(command, _outcome)| command.clone()).collect())
    }

    /// What came of the wall's founding act and of each of those commands.
    pub(crate) fn outcomes(&self) -> Result<Vec<Outcome>, Failure> {
        let mut outcomes = vec![self.world.founded()?];
        outcomes.extend(self.ran.lock()?.iter().map(|(_command, outcome)| outcome.clone()));
        Ok(outcomes)
    }

    /// Version 1 of the operation kind `name`, as the project declares it.
    pub(crate) fn version(&self, name: &str, body: Operation) -> Result<Version<Operation>, Failure> {
        Ok(Shelf::<Operation>::of(self.pwriter.wall()).declared(name, body)?.1)
    }

    /// The version after `earlier`, holding `body`.
    pub(crate) fn next_version(&self, earlier: &Version<Operation>, body: Operation) -> Result<Version<Operation>, Failure> {
        let row = (Operation::CLASS.number(), earlier.name().to_owned(), earlier.version(), earlier.encoded());
        Ok(Shelf::<Operation>::restored_from(self.pwriter.wall(), &[row])?.declared(earlier.name(), body)?.1)
    }

    /// The command by which the project declares `version`.
    fn declaring(&self, version: &Version<Operation>) -> Result<Command, Failure> {
        carry(&self.project, &self.defines.defines(version, &self.world.founded_declarations()?)?)
    }

    /// What comes of the project's declaring `version`.
    pub(crate) async fn project_applies(&self, version: &Version<Operation>) -> Result<Result<Outcome, EngineRefusal>, Failure> {
        Ok(self.pwriter.apply(self.declaring(version)?).await)
    }

    /// The project declares version 1 of `name`, then the wall moves to it.
    pub(crate) async fn hold(&self, name: &str, body: Operation) -> Result<(), Failure> {
        let version = self.version(name, body)?;
        let declared = applied(self.project_applies(&version).await?, "the project declares an operation kind")?;
        self.sealed.sealed(&self.lane.walls, &self.pwriter, declared.transaction(), &version).await?;
        let moved = self.defines.moved(&version, self.sealed.of(&version)?, &self.world.founded_declarations()?)?;
        self.runs(carry(&self.world, &moved)?, "the wall moves to an operation kind").await
    }

    /// The call of `lines` with `count` items by the wall's first agent, stating a tag of `tagged` when it is given.
    pub(crate) fn tags(&self, count: usize, tagged: Option<Uuid>) -> Result<Command, Failure> {
        Self::tags_of(&self.world, count, tagged)
    }

    /// The call of `lines` with `count` items by the agent `acting` signs as.
    pub(crate) fn tags_of(acting: &World, count: usize, tagged: Option<Uuid>) -> Result<Command, Failure> {
        let items = (0..count).map(|each| Ok(Item::of(&[("title", FactValue::text(format!("line {each}"))?)], &[]))).collect::<Result<Vec<_>, Failure>>()?;
        let units: Vec<(&str, Uuid)> = tagged.into_iter().map(|unit| ("on", unit)).collect();
        let given = Arguments::of(&[("tag", FactValue::text("a tag")?)], &units).listing("lines", items);
        Ok(acting.command("tags the lines", Vec::new())?.calling_giving("lines", 1, Primitive::Start, given)?)
    }
}
