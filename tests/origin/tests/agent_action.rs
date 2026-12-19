//! The agent and the action a trigger names (design.md E1; founder-rulings.md#trigger-and-action), through the engine's public typed path against a Postgres that
//! `DATABASE_URL` names; each test makes a database of its own on it. Each refusal stands beside its good case, so a refusal
//! cannot pass for the wrong reason. A test names its bar (core-rules.md): `enforced_` for the rules a bypass must not pass.

use unit::records::Stateful;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::id::{self, Uuid};
use base::fact::FactValue;
use record::fact::Stance;
use base::id as attribute;
use base::text;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;
use trigger::Row as TriggerRow;
use action::operation::Operation;
use engine::kind_rules::declaring::Declaring;
use engine::command::{Command, FactAsk, Founding, Starting};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::future::Future;
use std::sync::Arc;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

fn run<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// The sealer whose key every wall of these tests is anchored to (`anchor`), and which signs the heads of the blocks a move carries
/// (`support::declared_by`).
fn sealer(wall: base::id::Uuid) -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// The anchor an engine resumes a wall against: the store of signed heads and the sealer's key (design.md E5, section 11). The
/// store holds no head, so a wall opens as it was founded.
fn anchor() -> engine::walls::Anchor {
    // The key only: this sealer never signs, so any wall does.
    let key = sealer(base::id::Uuid::nil()).key();
    engine::walls::Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)
}

/// A database of its own, migrated, under an engine whose wall keys a key service of its own holds.
async fn fresh() -> Result<(Walls, String, Arc<dyn engine::keys::KeyService>), String> {
    let base = std::env::var("DATABASE_URL").map_err(|failure| format!("DATABASE_URL is not set: {failure}"))?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/origin_{}", id::issue()).replace('-', "");
    Postgres::create_database(&url).await.map_err(shown)?;
    let keys = engine::keys::empty();
    let service: Arc<dyn engine::keys::KeyService> = keys.clone();
    let walls = Walls::connect(&url, 4, service, anchor()).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok((walls, url, keys))
}

/// The attribute the agent kind states its state by: a unit these tests start states it "active".
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a02);

/// One origin: its ids and the secret of its key. The secret stays here; the engine is given the public key only.
struct Origin {
    origin: Uuid,
    key: Uuid,
    secret: [u8; 32],
    /// The first agent of the walls: the unit their founding act starts; every trigger of the origin names it.
    first: std::sync::Mutex<Option<(Uuid, Starting)>>,
    /// The project wall that declares the kinds the walls move to: the wall `founded` made for it, and until then an id no wall has.
    project: std::sync::Mutex<Uuid>,
    /// The agent the origin names before it has founded a wall: one of its own, no unit of any wall.
    unfounded: Uuid,
    action: Uuid,
    attribute: Uuid,
}

impl Origin {
    fn new(byte: u8) -> Self {
        Self { origin: id::issue(), key: id::issue(), secret: [byte; 32], first: std::sync::Mutex::new(None), project: std::sync::Mutex::new(id::issue()), unfounded: id::issue(), action: id::issue(), attribute: attribute::issue() }
    }

    /// The unit the founding act of the origin's wall starts as its first agent: every trigger of the origin names it.
    fn agent(&self) -> Result<Uuid, String> {
        match self.first.lock().map_err(shown)?.as_ref() {
            Some((_wall, first)) => Ok(first.unit()),
            None => Ok(self.unfounded),
        }
    }

    /// The project wall of the kinds this origin's walls move to.
    fn project(&self) -> Result<Uuid, String> {
        Ok(*self.project.lock().map_err(shown)?)
    }

    /// The version of the agent kind the founding act carries: its state, and the one attribute the commands state, not sensitive.
    fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, String> {
        let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|body| body.with(self.attribute, unit::records::Sensitivity::NotSensitive))
            .map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.project()?).declared("Agent", body).map_err(shown)?.1)
    }

    fn key_of(&self, key: Uuid, secret: &[u8]) -> Result<OriginKey, String> {
        let agent = self.agent()?;
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, secret).map_err(shown)
    }

    /// The origin's own private key.
    fn own(&self) -> Result<OriginKey, String> {
        self.key_of(self.key, &self.secret)
    }

    /// The signer of `key` for a trigger of `wall`: it signs the hash of the command it is given.
    fn signed(&self, wall: Uuid, key: OriginKey) -> Result<Signer, String> {
        self.signed_under(wall, key, None)
    }

    /// The signer of `key` for a trigger of `wall` that carries the custom key `custom`, when one is given.
    fn signed_under(&self, wall: Uuid, key: OriginKey, custom: Option<&str>) -> Result<Signer, String> {
        let id = id::issue();
        let agent = self.agent()?;
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::stored(custom)).map_err(shown)
    }

    /// The signer of `key` for a trigger of `wall` that names `agent`, whatever agent the key's row belongs to.
    fn signed_naming(&self, wall: Uuid, key: OriginKey, agent: Uuid) -> Result<Signer, String> {
        let id = id::issue();
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::Absent).map_err(shown)
    }

    /// The fact that puts a unit in its agent kind's one state.
    fn active(&self) -> Result<FactAsk, String> {
        Ok(FactAsk::new(STATE, FactValue::text(text::parse("active").map_err(shown)?).map_err(shown)?, Stance::Assert))
    }

    /// The two declarations the founding act makes, each one its agent kind names: the attribute the later commands state and the
    /// agent state, so the one source of the declarations is here.
    fn declarations(&self) -> Result<[FactDeclaration; 2], String> {
        let limits = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
        let declaration = FactDeclaration::parse(&self.attribute.to_string(), &limits).map_err(shown)?;
        let state = FactDeclaration::parse(&STATE.to_string(), &limits).map_err(shown)?;
        Ok([declaration, state])
    }

    /// `founding`, declaring what `declarations` holds.
    fn declared_at(&self, founding: Founding) -> Result<Founding, String> {
        let [declaration, state] = self.declarations()?;
        Ok(founding.declaring(declaration).declaring(state))
    }

    /// The agent kind version as a project wall declares it, or as a wall moves to it carrying the project's declaring act sealed
    /// (`declaring`), with the declarations the founding act makes.
    fn carried(&self, declaring: Option<Declaring>) -> Result<engine::kind_rules::carried::Carried, String> {
        match declaring {
            None => engine::kind_rules::carried::Carried::declared(self.project()?, &self.agent_kind()?, &self.declarations()?),
            Some(sealed) => engine::kind_rules::carried::Carried::moved(self.project()?, &self.agent_kind()?, sealed, &self.declarations()?),
        }
        .map_err(shown)
    }

    /// A command of `signer` that starts one unit stating `name`.
    fn starting_as(&self, signer: Signer, reason: &str, name: &str) -> Result<Command, String> {
        let name = FactValue::text(text::parse(name).map_err(shown)?).map_err(shown)?;
        let starting = Starting::of_version(&self.agent_kind()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, name, Stance::Assert));
        Ok(Command::new(signer, String::from(reason), Vec::new()).map_err(shown)?.starting(starting))
    }

    /// A wall of this origin: a project wall of its own declares the agent kind, and the wall's first key and its founding act, which
    /// moves to that kind carrying the project's founding act sealed and grants the first agent every operation, are written in one
    /// transaction, and nothing after it.
    async fn founded(&self, walls: &Walls) -> Result<Writer, String> {
        let project = Self { attribute: self.attribute, ..Self::new(0x50) };
        let (declared, act) = project.opened(walls, None).await?;
        *self.project.lock().map_err(shown)? = declared.wall();
        let declaring = support::declared_by(walls, &declared, act, &sealer(declared.wall())).await?;
        Ok(self.opened(walls, Some(declaring)).await?.0)
    }

    /// A wall of this origin founded with its founding act, which declares the agent kind when `declaring` is none (the origin's wall
    /// is then its own project) and moves to it as the project declared it otherwise; the writer and the founding transaction.
    async fn opened(&self, walls: &Walls, declaring: Option<Declaring>) -> Result<(Writer, Uuid), String> {
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        let wall = foundation.wall();
        if declaring.is_none() {
            *self.project.lock().map_err(shown)? = wall;
        }
        let first = Starting::of_version(&self.agent_kind()?).map_err(shown)?;
        *self.first.lock().map_err(shown)? = Some((wall, first.clone()));
        let carried = self.carried(declaring)?;
        let mut founding = self.declared_at(Founding::new(self.signed(wall, self.own()?)?, String::from("founds the wall"), first, &carried).map_err(shown)?)?;
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let (writer, outcome) = walls.found(foundation, self.own()?.public(), Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
        let act = applied_act(Ok(outcome), "the founding act")?;
        Ok((writer, act))
    }
}

/// How many triggers the wall holds: what a command refused before it is written leaves unchanged.
async fn triggers_held(walls: &Walls, by: &Writer) -> Result<usize, String> {
    let select = &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?;
    Ok(walls.select::<TriggerRow<base::mark::Read>>(by, select).await.map_err(shown)?.len())
}

fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<(), String> {
    applied_act(got, what).map(|_act| ())
}

/// The outcome must be an applied command; the transaction that applied it is returned.
fn applied_act(got: Result<Outcome, Refusal>, what: &str) -> Result<Uuid, String> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done.transaction()),
        other => Err(format!("{what}: want Applied, got {other:?}")),
    }
}

fn unproven(got: Result<Outcome, Refusal>, why: TriggerRefusal, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Unproven(found)) if found == why => Ok(()),
        other => Err(format!("{what}: want Unproven({why:?}, {}), got {other:?}", why.code())),
    }
}

async fn key_rows(walls: &Walls, by: &Writer) -> Result<Vec<KeyRow<base::mark::Read>>, String> {
    let select = &Read::<KeyRow<base::mark::Read>>::of().map_err(shown)?;
    walls.select::<KeyRow<base::mark::Read>>(by, select).await.map_err(shown)
}

#[test]
fn enforced_a_claim_names_only_the_agent_its_key_belongs_to_beside_its_good_case() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        let wall = writer.wall();
        let held = triggers_held(&walls, &writer).await?;
        // The key's row names the first agent: a claim naming it is run.
        let command = origin.starting_as(origin.signed_naming(wall, origin.own()?, origin.agent()?)?, "its own agent", "a name")?;
        applied(writer.apply(command).await, "a claim naming the agent its key belongs to")?;
        let after_good = triggers_held(&walls, &writer).await?;
        if Some(after_good) != held.checked_add(1) {
            return Err(String::from("the good claim wrote no trigger"));
        }
        // The same key, validly signing a claim that names another agent: refused with its own code, and nothing is written.
        let other_agent = id::issue();
        let command = origin.starting_as(origin.signed_naming(wall, origin.own()?, other_agent)?, "another agent", "a name")?;
        unproven(writer.apply(command).await, TriggerRefusal::AgentOfAnotherKey, "a claim naming another agent than its key's")?;
        if triggers_held(&walls, &writer).await? != after_good {
            return Err(String::from("a claim of another agent wrote a trigger"));
        }
        let rows = key_rows(&walls, &writer).await?;
        let own_agent = origin.agent()?;
        if !rows.iter().any(|row| row.public().agent() == own_agent) {
            return Err(String::from("the key row does not name its agent"));
        }
        Ok(())
    })
}

#[test]
fn enforced_the_action_a_claim_names_is_the_operation_the_command_calls_beside_its_good_case() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        let wall = writer.wall();
        let key = origin.own()?;
        let agent = origin.agent()?;
        let command = origin.starting_as(origin.signed(wall, origin.own()?)?, "an act", "a name")?;
        let hash = command.hash().map_err(shown)?;
        // A trigger signed elsewhere over this command's hash, naming the action of the given operation.
        let delivered = |operation: Operation| -> Result<Command, String> {
            let action = operation.action().map_err(shown)?;
            let id = id::issue();
            let named = |name: Named| match name {
                Named::Wall => wall,
                Named::Id => id,
                Named::Agent => agent,
                Named::Action => action,
            };
            let claim = trigger::claim::Claim::new(&key, named, hash, trigger::claim::Custom::Absent).map_err(shown)?;
            Ok(command.clone().delivered(claim.sign(&key).map_err(shown)?))
        };
        let held = triggers_held(&walls, &writer).await?;
        // The command starts a unit: a claim naming the action of another operation is refused, writing nothing.
        unproven(writer.apply(delivered(Operation::Move)?).await, TriggerRefusal::ActionNotOperation, "a claim naming the action of Move over a Start")?;
        unproven(writer.apply(delivered(Operation::Found)?).await, TriggerRefusal::ActionNotOperation, "a claim naming the action of Found over a Start")?;
        if triggers_held(&walls, &writer).await? != held {
            return Err(String::from("a claim of another action wrote a trigger"));
        }
        applied(writer.apply(delivered(Operation::Start)?).await, "a claim naming the action of the operation the command calls")?;
        // The origin's own signer names the operation's action itself.
        applied(writer.apply(origin.starting_as(origin.signed(wall, origin.own()?)?, "signed here", "another name")?).await, "the signer's own command")
    })
}
