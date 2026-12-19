//! A wall as a developer opens one, held once for the two test files (SSOT): a wall founded on an engine with its first agent and
//! the agent kind, the declarations of its facts and measures, and the move of a wall to a kind version a project declared
//! (design.md 4.7: "a developer's kinds are held once, in the project, a wall of definitions with no business data. Each wall takes
//! a version by its own sealed move act"). Every call goes through the engine's one typed door (`Writer::apply`); no row is written
//! by hand. A wall's first agent is started under the Agent kind and only an agent is: a unit of the product is started under a
//! kind of its own. The database each test runs on is made by the test file, which owns its setup.

use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::text;
use engine::command::{Command, Declare, DeclaringCommand, FactAsk, Founding, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use base::id as measure;
use record::path::Move;
use record::value::Permit;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::Version;

/// The attribute the kinds of these tests state their state by: a unit these tests start states it "active".
pub const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a02);

/// A failure as the text a test returns.
pub fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// The widest limits a fact of `tag` takes, so a test kind's fact is held to its type and no narrower.
#[must_use]
pub fn widest(tag: FactType) -> StatedLimits {
    match tag {
        FactType::Time => StatedLimits::time(0, i64::MAX),
        FactType::Amount => StatedLimits::amount(-i64::MAX, i64::MAX),
        FactType::YesNo => StatedLimits::yes_no(0, 1),
        FactType::Text => StatedLimits::text(0, 1_048_576, engine::declaration::format::every()),
        FactType::Bytes => StatedLimits::bytes(0, 1_048_576),
        FactType::Number => StatedLimits::number(i64::MIN, i64::MAX),
        FactType::Decimal => StatedLimits::decimal(2, -i64::MAX, i64::MAX),
    }
}

/// The side a row's `yes` or `no` declares.
#[must_use]
pub const fn permit(allowed: bool) -> Permit {
    if allowed { Permit::Allowed } else { Permit::Refused }
}

/// The fact that puts a unit in the one state its kind starts in.
///
/// # Errors
/// The text type's refusal.
pub fn active() -> Result<FactAsk, String> {
    Ok(FactAsk::new(STATE, FactValue::text(text::parse("active").map_err(shown)?).map_err(shown)?, Stance::Assert))
}

/// The outcome must be an applied command.
///
/// # Errors
/// Anything else, shown.
pub fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<(), String> {
    applied_act(got, what).map(|_act| ())
}

/// The outcome must be an applied command; the transaction that applied it is returned, which a project's declaring act is read back by
/// (`support::declared_by`).
///
/// # Errors
/// Anything else, shown.
pub fn applied_act(got: Result<Outcome, Refusal>, what: &str) -> Result<Uuid, String> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done.transaction()),
        other => Err(format!("{what}: want Applied, got {other:?}")),
    }
}

/// The outcome must be a recorded refusal whose code is exactly `code`: recorded in full, or, when the agent's last act was refused
/// by the same cause, by its repeat row (Decided 2026-11-14b, A and B), which names the same cause.
///
/// # Errors
/// Anything else, shown.
pub fn refused(got: Result<Outcome, Refusal>, code: &str, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Refused(done)) if done.cause().code() == code => Ok(()),
        Ok(Outcome::Repeated(done)) if done.cause().code() == code => Ok(()),
        other => Err(format!("{what}: want Refused with {code}, got {other:?}")),
    }
}

/// The declarations of `facts`, each attribute with its limits: the one source of the declarations a wall makes (`Wall::declare`) and of
/// what a kind version that names them is carried with (`standing`).
///
/// # Errors
/// A declaration's refusal, shown.
pub fn declarations(facts: &[(Uuid, StatedLimits)]) -> Result<Vec<FactDeclaration>, String> {
    facts.iter().map(|(attribute, limits)| FactDeclaration::parse(&attribute.to_string(), limits).map_err(shown)).collect()
}

/// The declarations of `facts`, and of the state attribute every wall's founding act declares: what a kind version that names them is
/// carried with (`Carried::declared`, `Carried::moved`).
///
/// # Errors
/// A declaration's refusal, shown.
pub fn standing(facts: &[(Uuid, StatedLimits)]) -> Result<Vec<FactDeclaration>, String> {
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let mut every = declarations(facts)?;
    every.push(state);
    Ok(every)
}

/// A wall on an engine: its id, its origin's key, its first agent and the writer that takes its commands.
pub struct Wall {
    id: Uuid,
    /// The origin's key, made again for each signer from its ids and secret (`key`): a signer takes the key it signs with.
    origin: Uuid,
    key_id: Uuid,
    secret: Vec<u8>,
    agent: Uuid,
    action: Uuid,
    writer: Writer,
    /// The transaction of the founding act: the wall's own declaration of the Agent kind when the wall is a project.
    founding: Uuid,
}

impl std::fmt::Debug for Wall {
    /// The wall's id only: its secret and its writer are not shown.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Wall").field("id", &self.id).finish_non_exhaustive()
    }
}

/// The signer of `key` for a trigger of `wall`, naming `agent` and `action`, with a custom key of its own.
fn signed(key: OriginKey, wall: Uuid, agent: Uuid, action: Uuid) -> Result<Signer, String> {
    let id = id::issue();
    let custom = format!("key-{id}");
    let named = |name: Named| match name {
        Named::Wall => wall,
        Named::Id => id,
        Named::Agent => agent,
        Named::Action => action,
    };
    Signer::new(key, named, trigger::claim::Custom::Key(custom.clone())).map_err(shown)
}

/// The version of the Agent kind a wall's founding act carries, and the project that declares it: its state and no other fact. An
/// agent declares no measure, so an agent holds no value.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body).map_err(shown)?.1)
}

impl Wall {
    /// A project wall founded on `walls`: the engine issues its id, the origin's public key and the founding act are written in one
    /// transaction and the private key never reaches the engine. The founding act starts its first agent under the Agent kind, which
    /// the project declares itself in that act (`Carried::declared` under its own id), grants it every operation and declares the
    /// attribute of the state.
    ///
    /// # Errors
    /// Any refusal of the founding act, shown.
    pub async fn found(walls: &Walls) -> Result<Self, String> {
        Self::open(walls, None).await
    }

    /// A wall founded on `walls` under `project`: its founding act is as a project's but for the Agent kind, which it moves to as
    /// `project` declared it, carrying the project's founding act sealed (`support::declared_by`, signed by `sealer`).
    ///
    /// # Errors
    /// The project's act read back, or any refusal of the founding act, shown.
    pub async fn found_under(walls: &Walls, project: &Self, sealer: &sealer::signing::Sealer) -> Result<Self, String> {
        Self::open(walls, Some((project, sealer))).await
    }

    async fn open(walls: &Walls, under: Option<(&Self, &sealer::signing::Sealer)>) -> Result<Self, String> {
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        let id = foundation.wall();
        let project = match under {
            None => id,
            Some((project, _sealer)) => project.id,
        };
        let first = Starting::of_version(&agent_kind(project)?).map_err(shown)?;
        let (origin, agent, action) = (id::issue(), first.unit(), id::issue());
        let secret: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let key_id = id::issue();
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key_id, KeyNamed::Agent => agent }, &secret).map_err(shown)?;
        let public = key.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
        let carried = match under {
            None => Carried::declared(id, &agent_kind(id)?, [&state]),
            Some((project, sealer)) => {
                let declaring = support::declared_by(walls, &project.writer, project.founding, sealer).await?;
                Carried::moved(project.id, &agent_kind(project.id)?, declaring, [&state])
            }
        }
        .map_err(shown)?;
        let mut founding = Founding::new(signed(key, id, agent, action)?, String::from("founds the wall"), first, &carried).map_err(shown)?;
        founding = founding.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let (writer, outcome) = walls.found(foundation, public, Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
        let founding = applied_act(Ok(outcome), "the founding act")?;
        Ok(Self { id, origin, key_id, secret, agent, action, writer, founding })
    }

    /// The version of the Agent kind the wall's first agent was started under: the kind of an agent only, which declares no measure.
    ///
    /// # Errors
    /// The abstract unit's refusal of the kind's name.
    pub fn agent_kind(&self) -> Result<Version<unit::agent::Agent>, String> {
        agent_kind(self.id)
    }

    /// The wall's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The unit of the wall's first agent.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The writer that takes the wall's commands.
    #[must_use]
    pub const fn writer(&self) -> &Writer {
        &self.writer
    }

    /// The signer of a trigger of the wall, with a custom key of its own.
    ///
    /// # Errors
    /// The key's or the signer's refusal.
    pub fn received(&self) -> Result<Signer, String> {
        signed(self.key()?, self.id, self.agent, self.action)
    }

    fn key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key_id, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    /// A command of `reason` with no path and no start yet.
    ///
    /// # Errors
    /// The signer's or the command's refusal.
    pub fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.received()?, String::from(reason), Vec::new()).map_err(shown)
    }

    /// A command of `reason` with these paths.
    ///
    /// # Errors
    /// The signer's or the command's refusal.
    pub fn command_moving(&self, reason: &str, moves: Vec<Move>) -> Result<Command, String> {
        Command::new(self.received()?, String::from(reason), moves).map_err(shown)
    }

    /// The wall declares each of `facts` with its limits and each of `measures`, in one command that declares and does nothing else.
    ///
    /// # Errors
    /// A declaration's or the wall's refusal, shown.
    pub async fn declare(&self, facts: &[(Uuid, StatedLimits)], measures: &[Uuid], reason: &str) -> Result<(), String> {
        let mut declaring = DeclaringCommand::new(self.received()?, String::from(reason)).map_err(shown)?;
        for declaration in declarations(facts)? {
            declaring = declaring.declaring(Declare::Fact(declaration));
        }
        for each in measures {
            declaring = declaring.declaring(Declare::Measure(measure::parse(&each.to_string()).map_err(shown)?));
        }
        applied(self.writer.apply(declaring).await, reason)
    }

    /// The wall's act that carries `carried`: the project's act that declares a version, or the wall's own act that moves to it. The
    /// version is a `Carried`, so the declarations of every attribute it names were shown when it was made. The transaction of the act is
    /// returned.
    ///
    /// # Errors
    /// The act's refusal, shown.
    pub async fn carry(&self, carried: &Carried, reason: &str) -> Result<Uuid, String> {
        let mut command = self.command(reason)?;
        for fact in carried.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        applied_act(self.writer.apply(command).await, reason)
    }
}
