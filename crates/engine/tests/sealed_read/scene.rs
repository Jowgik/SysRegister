//! The scene: a project that declares the kind Note (a state open or closed, and a sensitive fact `secret` that a rule holds to
//! anything but "forbidden"), and a wall that moves to it.

use crate::common::{Lane, World, applied, lane, ok, shown};
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::outcome::Applied;
use engine::refusal::Refusal;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::carry::carry;

/// The kind of the scene's units.
pub(crate) const NOTE: &str = "note";

pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) state: Uuid,
    pub(crate) secret: Uuid,
    pub(crate) note: Version<Entity>,
}

/// The kind Note: open and closed, a sensitive `secret`, and the rule that the secret is never "forbidden".
fn note_body(state: Uuid, secret: Uuid) -> Result<Entity, String> {
    let forbidden = FactValue::text("forbidden").map(Value::fact).map_err(shown)?;
    let rule = Guard::declared(Operand::Fact { holder: Holder::Unit, attribute: secret, fact_type: FactType::Text }, Operator::NotEqual, Operand::Constant(forbidden)).map_err(shown)?;
    Entity::new(state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|kind| kind.with(secret, Sensitivity::Sensitive))
        .and_then(|kind| kind.then("open", "closed"))
        .and_then(|kind| kind.then("closed", "open"))
        .and_then(|kind| kind.ruled(rule))
        .map_err(shown)
}

/// A text fact asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(held).map_err(shown)?, Stance::Assert))
}

impl Scene {
    pub(crate) async fn new() -> Result<Self, String> {
        let lane = lane().await?;
        let (state, secret) = (id::issue(), id::issue());
        let mut world = World::generic();
        world.attribute = state;
        let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await?;
        let declare = |attribute: Uuid| FactDeclaration::parse(&attribute.to_string(), &World::any_text()).map(Declare::Fact).map_err(shown);
        ok(pwriter.apply(project.declaring("declares the secret the kind names")?.declaring(declare(secret)?)).await, "the project declares the secret")?;
        let (_shelf, note) = Shelf::<Entity>::of(pwriter.wall()).declared(NOTE, note_body(state, secret)?).map_err(shown)?;
        let standing = [FactDeclaration::parse(&state.to_string(), &World::any_text()).map_err(shown)?, FactDeclaration::parse(&secret.to_string(), &World::any_text()).map_err(shown)?];
        let declared = defines.defines(&note, &standing).map_err(shown)?;
        let act = applied(pwriter.apply(carry(&project, &declared)?).await, "the project declares the note kind")?.transaction();
        let sealed = support::declared_by(&lane.walls, &pwriter, act, &crate::common::sealer_of(pwriter.wall())).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        ok(writer.apply(world.bootstrap()?.declaring(declare(secret)?)).await, "the wall declares the secret")?;
        let moved = engine::kind_rules::carried::Carried::moved(pwriter.wall(), &note, sealed, &standing).map_err(shown)?;
        ok(writer.apply(carry(&world, &moved)?).await, "the wall moves to the note kind")?;
        Ok(Self { lane, world, writer, state, secret, note })
    }

    /// A note started open, its secret `secret`.
    pub(crate) fn starting(&self, secret: &str) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.note).map_err(shown)?.stating(text(self.state, "open")?).stating(text(self.secret, secret)?))
    }

    /// The command that starts `note`.
    pub(crate) fn starts(&self, note: &Starting) -> Result<Command, String> {
        self.world.starts(note)
    }

    /// The command that states `ask` of the unit `unit`.
    pub(crate) fn states(&self, unit: Uuid, ask: FactAsk) -> Result<Command, String> {
        Ok(self.world.command("states a fact", Vec::new())?.changing(Changing::new(unit).stating(ask)))
    }

    pub(crate) async fn send(&self, command: Command) -> Result<Outcome, Refusal> {
        self.writer.apply(command).await
    }

    /// A note started with the secret `secret`, applied.
    pub(crate) async fn started(&self, secret: &str) -> Result<(Uuid, Applied), String> {
        let note = self.starting(secret)?;
        let done = applied(self.send(self.starts(&note)?).await, "a note is started")?;
        Ok((note.unit(), done))
    }
}
