//! The units that hold value: the Entity kinds a wall that is its own project declares for them, the start of a unit under one, and
//! the path between two of them, made from the kinds they are pinned to.

use crate::world::{AGENT_STATE, World};
use base::id::Uuid;
use engine::command::{Command, Starting};
use record::path::Move;
use record::value::{Permit, Sides};
use support::failure::Failure;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// A unit started under a kind of the world: its id and the version of the kind it is pinned to, which a path is made from.
#[derive(Debug, Clone)]
pub struct Holder {
    pub unit: Uuid,
    pub kind: Version<Entity>,
}

/// The name of the kind of the units that may owe, may hold, both or neither.
#[must_use]
pub const fn kind_name(sides: &Sides) -> &'static str {
    match (matches!(sides.owe(), Permit::Allowed), matches!(sides.hold(), Permit::Allowed)) {
        (true, true) => "owes and holds",
        (true, false) => "owes",
        (false, true) => "holds",
        (false, false) => "neither",
    }
}

/// A path of `minor` in `measure` from one unit to another, built from the kinds the two units are started under: a kind that does
/// not declare the measure gives no path.
///
/// # Errors
/// The refusal of the two kinds, or of the amount.
pub fn path(measure: Uuid, minor: i64, from: &Holder, to: &Holder) -> Result<Move, Failure> {
    Ok(engine::kind_rules::judge::Declared::between(measure, from.unit, &from.kind, to.unit, &to.kind)?.moving(minor)?)
}

impl World {
    /// The Entity kind `name` of the wall's project (the wall itself, for a world that is its own project), for units whose sides are
    /// `sides`: it starts them in "active", describes the world's attribute, and declares `measures` and no other (a kind that declares
    /// no measure holds no value, JG1236). The project declares it (`moves_by`); a wall moves to it carrying that act.
    ///
    /// # Errors
    /// The kind's refusal.
    pub fn kind_measuring(&self, name: &str, sides: Sides, measures: &[Uuid]) -> Result<Version<Entity>, Failure> {
        let mut body = Entity::new(AGENT_STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|body| body.with(self.attribute, Sensitivity::NotSensitive))
            .map(|body| body.valued(sides))?;
        for measure in measures {
            body = body.measuring(*measure)?;
        }
        Ok(Shelf::<Entity>::of(self.project).declared(name, body)?.1)
    }

    /// The command by which the wall, a project, moves to its kind version `version`, with the proof that the declarations of its
    /// founding cover what it names.
    ///
    /// # Errors
    /// The refusal of a declaration, of the carried version or of the command.
    pub fn moves_to_kind(&self, version: &Version<Entity>) -> Result<Command, Failure> {
        let carried = engine::kind_rules::carried::Carried::declared(self.wall, version, &self.founded_declarations()?)?;
        let mut command = self.command("moves to the kind of a unit", Vec::new())?;
        for fact in carried.facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The start of a unit of this world under the kind version `kind`, in its state with one fact and no value; the engine issued its
    /// unit's id.
    ///
    /// # Errors
    /// The refusal of the start, or of a fact it states.
    pub fn starting_under(&self, kind: Version<Entity>) -> Result<(Starting, Holder), Failure> {
        let start = Starting::of_version(&kind)?.stating(self.active()?).stating(self.fact("a name")?);
        let holder = Holder { unit: start.unit(), kind };
        Ok((start, holder))
    }
}

/// A world whose units start in the one state "a", stated by one attribute of its own.
pub trait Stating {
    /// The attribute the world's units state their state by.
    fn stated_by(&self) -> Uuid;
}

impl Stating for World {
    fn stated_by(&self) -> Uuid {
        self.attribute
    }
}

/// A start of a unit of `kind`, a kind version in force: its sides are the kind's, in its first state "a", stated by the world's
/// attribute.
///
/// # Errors
/// The refusal of the start, or of the fact it states.
pub fn opened<W: Stating>(world: &W, kind: &Version<Entity>) -> Result<Starting, Failure> {
    Ok(Starting::of_version(kind)?.stating(engine::command::FactAsk::new(world.stated_by(), base::fact::FactValue::text("a")?, record::fact::Stance::Assert)))
}

/// The Entity kind whose one state "a" is stated by the world's attribute, with the sides `sides`, holding value in `held`.
///
/// # Errors
/// The kind's refusal.
pub fn valued<W: Stating>(world: &W, held: Uuid, sides: Sides) -> Result<Entity, Failure> {
    Ok(Entity::new(world.stated_by(), "a", Sensitivity::NotSensitive, unit::access::Access::Open)?.valued(sides).measuring(held)?)
}
