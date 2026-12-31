//! The acts by which a project declares a kind version and a wall carries it (design.md 4.7: each wall takes a version by its own
//! sealed move act, which holds the whole version).

use crate::lane::Founded;
use crate::outcome::applied;
use crate::world::World;
use base::id::Uuid;
use engine::command::Command;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::walls::Walls;
use engine::writer::Writer;
use support::failure::Failure;
use support::project::sealer_of;
use unit::shelf::{Body, Shelf, Version};

/// The command whose action carries the kind version `carried` holds, and nothing else.
///
/// # Errors
/// The refusal of the command, or of the version's facts.
pub fn carry<W: Carrier + ?Sized>(world: &W, carried: &Carried) -> Result<Command, Failure> {
    let mut command = world.signed("carries a kind version")?;
    for fact in carried.facts()? {
        command = command.action_stating(fact);
    }
    Ok(command)
}

/// The act by which the project `project` declares `version`, applied and sealed.
///
/// # Errors
/// The refusal of the command or of the version, the act is not applied, or its block cannot be read back sealed.
pub async fn declares<P: Projected, B: Body>(walls: &Walls, project: &P, version: &Version<B>) -> Result<Declaring, Failure> {
    let world = project.world();
    let mut command = world.signed("the project declares a kind")?;
    for fact in Carried::declared(world.wall(), version, &world.standing()?)?.facts()? {
        command = command.action_stating(fact);
    }
    let declared = applied(project.writer().apply(command).await, "the project declares a kind")?.transaction();
    support::declared_by(walls, project.writer(), declared, &sealer_of(project.writer().wall())).await
}

/// The wall of a project founded as a project (design.md 4.7, 8: an org is the dev wall, a project is a product wall): the one value a
/// scene defines a kind version by, and the one a consumer wall is founded under. It is made only by `Lane::found_project`, which founds
/// a `.projected()` world, so a kind defined from any other world does not compile.
#[derive(Debug, Clone)]
pub struct ProjectWall {
    wall: Uuid,
    founding: Declaring,
}

impl ProjectWall {
    /// Made by the lane that founds the project.
    pub(crate) const fn of(wall: Uuid, founding: Declaring) -> Self {
        Self { wall, founding }
    }

    /// The project's wall, which every consumer of its kinds names.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The project's founding act, sealed, which a consumer's founding act carries.
    #[must_use]
    pub const fn founding(&self) -> &Declaring {
        &self.founding
    }

    /// `version` as this project declares it, with `declarations` standing for the attributes it names.
    ///
    /// # Errors
    /// `Carried::declared`'s refusal.
    pub fn defines<'a, B: Body>(&self, version: &Version<B>, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Carried, engine::cause::Cause> {
        Carried::declared(self.wall, version, declarations)
    }

    /// `version` as a wall moves to it carrying `declaring`, the act by which this project declared it, sealed.
    ///
    /// # Errors
    /// `Carried::moved`'s refusal.
    pub fn moved<'a, B: Body>(&self, version: &Version<B>, declaring: Declaring, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Carried, engine::cause::Cause> {
        Carried::moved(self.wall, version, declaring, declarations)
    }
}

impl Project for ProjectWall {
    fn project(&self) -> Uuid {
        self.wall
    }
}

/// What holds a project's kinds: the project's wall, and the versions it declares.
pub trait Project {
    /// The project's wall.
    fn project(&self) -> Uuid;

    /// Version 1 of the kind `name`, as the project declares it.
    ///
    /// # Errors
    /// The kind's refusal.
    fn version_of<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, Failure> {
        Ok(Shelf::<B>::of(self.project()).declared(name, body)?.1)
    }
}

impl Project for World {
    fn project(&self) -> Uuid {
        self.project
    }
}

/// A world whose wall carries the kind versions its project declares: its wall, its signed command, and the declarations that
/// stand for what its kinds name.
pub trait Carrier: Project {
    /// The world's wall.
    fn wall(&self) -> Uuid;

    /// A command of the world, signed by its origin, with `reason` and no path.
    ///
    /// # Errors
    /// The command's refusal.
    fn signed(&self, reason: &str) -> Result<Command, Failure>;

    /// The declarations that stand for the attributes the world's kinds name.
    ///
    /// # Errors
    /// A declaration's refusal.
    fn standing(&self) -> Result<Vec<FactDeclaration>, Failure>;

    /// The command whose action carries `version` of the project's kind into the wall, with `declaring`, the project's act that
    /// declared it, sealed.
    ///
    /// # Errors
    /// The carried version's or the command's refusal.
    fn carries<B: Body>(&self, version: &Version<B>, declaring: Declaring) -> Result<Command, Failure> {
        carry(self, &Carried::moved(self.project(), version, declaring, &self.standing()?)?)
    }

    /// The command that carries `version` into the wall: the project declares the version first, and the command carries that act
    /// sealed (`support::declared_by`).
    fn carrying<P: Projected, B: Body>(&self, walls: &Walls, project: &P, version: &Version<B>) -> impl Future<Output = Result<Command, Failure>> {
        async move {
            let sealed = declares(walls, project, version).await?;
            self.carries(version, sealed)
        }
    }
}

impl Carrier for World {
    fn wall(&self) -> Uuid {
        self.wall
    }

    fn signed(&self, reason: &str) -> Result<Command, Failure> {
        self.command(reason, Vec::new())
    }

    fn standing(&self) -> Result<Vec<FactDeclaration>, Failure> {
        self.standing_declarations()
    }
}

/// A project's founded wall: its world and the writer of its wall.
pub trait Projected {
    /// The world the project's wall was founded for.
    type World: Carrier;

    /// The project's world.
    fn world(&self) -> &Self::World;

    /// The writer of the project's wall.
    fn writer(&self) -> &Writer;
}

impl Projected for Founded {
    type World = World;

    fn world(&self) -> &World {
        &self.world
    }

    fn writer(&self) -> &Writer {
        &self.writer
    }
}
