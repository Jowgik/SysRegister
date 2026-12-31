//! The scene every test that moves a wall to a kind version stands on, made once (SSOT): a project wall founded on a real database,
//! a wall of definitions that declares the attributes its kinds name and each kind version by an act of its own (design.md 4.7: "A
//! developer's kinds are held once, in the project, a wall of definitions with no business data"), and the sealed act by which the
//! project declared a version, as the project's wall sealed it (`declared_by`), which a move to that version carries. No input of the
//! act is random but the ids every wall issues; no row is made by hand.

use crate::declared_by;
use crate::failure::Failure;
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::command::{Changing, Command, FactAsk, Founding, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::outcome::Outcome;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use contract::place::{KeyIds, Place};
use record::fact::Stance;
use serde_json::{Value, json};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::mods::Mod;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};

/// The name of the project's agent kind.
const AGENT: &str = "Agent";

/// Runs `future` on a runtime of four workers.
///
/// # Errors
/// The runtime could not be built; the thread is ending, so it can enter no runtime; the future's own error.
pub fn run<T>(future: impl Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) => tokio::task::block_in_place(|| handle.block_on(future)),
        Err(outside) if outside.is_missing_context() => {
            let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).thread_stack_size(32 * 1024 * 1024).enable_all().build()?;
            runtime.block_on(future)
        }
        Err(ending) => Err(Failure::missing("runtime a thread that is ending can enter", &ending)),
    }
}

/// The key every wall of the scene is anchored to (`engine_on`). Its public key is what the callers read; they never sign
/// with it, so any wall does.
#[must_use]
pub fn sealer() -> ::sealer::signing::Sealer {
    sealer_of(Uuid::nil())
}

/// The sealer of `wall`, which signs the heads of the blocks `wall`'s move carries (`declared_by`).
#[must_use]
pub fn sealer_of(wall: Uuid) -> ::sealer::signing::Sealer {
    ::sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// An engine on a database of its own, created and migrated, under the key service `keys`.
///
/// # Errors
/// `DATABASE_URL` unset or without a database name; the database could not be created, connected or migrated.
pub async fn engine_on(keys: &Arc<dyn engine::keys::KeyService>) -> Result<Walls, Failure> {
    let named = std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))?;
    let (server, _database) = named.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
    let url = format!("{server}/{}", format!("scene_{}", id::issue()).replace('-', ""));
    Postgres::create_database(&url).await?;
    let service: Arc<dyn engine::keys::KeyService> = keys.clone();
    let sealed = sealer().key();
    let anchor = engine::walls::Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealed)), sealed);
    let walls = Walls::connect(&url, 16, service, anchor).await?;
    walls.migrate().await?;
    Ok(walls)
}

/// The six attributes an act that declares a version states, in the order the engine declares them: the act, the project, the
/// name, the version, the class and the body. Read from the engine's own declarations of them (`Carried::built_in`), so no test
/// restates an id.
///
/// # Errors
/// The engine's refusal of its built-in declarations, or fewer than six of them.
pub fn carried_attributes() -> Result<[Uuid; 6], Failure> {
    let rows = Carried::built_in(id::issue(), 1)?;
    let mut attributes = rows.iter().map(|row| row.declaration().attribute());
    let mut next = || attributes.next().ok_or_else(|| Failure::missing("sixth of the carried attributes", &rows));
    Ok([next()?, next()?, next()?, next()?, next()?, next()?])
}

/// The attribute `attribute`, a text, as a founding act declares it.
///
/// # Errors
/// The declaration's refusal.
pub fn declaration_of(attribute: Uuid) -> Result<FactDeclaration, Failure> {
    let any = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
    Ok(FactDeclaration::parse(&attribute.to_string(), &any)?)
}

/// A wall of the scene: the ids its acts are signed under, its state attribute and the attributes beside it that it declares.
pub struct World {
    pub wall: Uuid,
    pub origin: Uuid,
    pub key: Uuid,
    pub secret: Vec<u8>,
    pub agent: Uuid,
    pub action: Uuid,
    pub state: Uuid,
    pub project: Uuid,
    /// The attributes beside `state` that the wall declares.
    pub others: Vec<Uuid>,
    /// The sealed acts by which the project declared kind versions, by the kind's name and version: what a move to a version carries.
    pub sealed: Mutex<BTreeMap<(String, i64), Declaring>>,
}

impl World {
    #[must_use]
    pub fn new() -> Self {
        Self {
            wall: id::issue(),
            origin: id::issue(),
            key: id::issue(),
            secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect(),
            agent: id::issue(),
            action: id::issue(),
            state: id::issue(),
            project: id::issue(),
            others: Vec::new(),
            sealed: Mutex::new(BTreeMap::new()),
        }
    }

    /// # Errors
    /// The key's refusal.
    pub fn origin_key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret)?)
    }

    /// # Errors
    /// The signer's refusal.
    pub fn signer(&self) -> Result<Signer, Failure> {
        let trigger = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => trigger,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Ok(Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(format!("key-{trigger}")))?)
    }

    /// # Errors
    /// The command's refusal of the reason.
    pub fn command(&self, reason: &str) -> Result<Command, Failure> {
        Ok(Command::new(self.signer()?, String::from(reason), Vec::new())?)
    }

    /// The act by which the wall moves to `version`, carrying the sealed act by which the project declared it.
    ///
    /// # Errors
    /// The project declared no such version; a refusal of the act.
    pub fn carries<B: Body>(&self, version: &Version<B>) -> Result<Command, Failure> {
        let mut command = self.command("carries a kind version")?;
        let declaring = self.sealed.lock()?.get(&(version.name().to_owned(), version.version())).cloned().ok_or_else(|| Failure::missing("sealed act that declares this version", &(version.name(), version.version())))?;
        for fact in Carried::moved(self.project, version, declaring, [&self.state_declared()?])?.facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The state attribute, a text, as the founding act declares it: the agent kind it founds the wall with names it.
    ///
    /// # Errors
    /// The declaration's refusal.
    pub fn state_declared(&self) -> Result<FactDeclaration, Failure> {
        declaration_of(self.state)
    }

    /// Every attribute the wall declares, the state first.
    ///
    /// # Errors
    /// The declaration's refusal.
    pub fn declarations(&self) -> Result<Vec<FactDeclaration>, Failure> {
        std::iter::once(&self.state).chain(&self.others).map(|attribute| declaration_of(*attribute)).collect()
    }

    /// # Errors
    /// The start's or the fact's refusal.
    pub fn listed(&self, kind: &Version<Entity>) -> Result<Starting, Failure> {
        Ok(Starting::of_version(kind)?.stating(FactAsk::new(self.state, FactValue::text("open")?, Stance::Assert)))
    }

    /// # Errors
    /// The start's or the fact's refusal.
    pub fn listed_modded(&self, made: &Mod<Entity>) -> Result<Starting, Failure> {
        Ok(Starting::of_mod(made)?.stating(FactAsk::new(self.state, FactValue::text("open")?, Stance::Assert)))
    }

    /// # Errors
    /// The fact's or the command's refusal.
    pub fn moves(&self, unit: Uuid, to: &str) -> Result<Command, Failure> {
        let change = Changing::new(unit).stating(FactAsk::new(self.state, FactValue::text(to)?, Stance::Assert));
        Ok(self.command("moves a listing")?.changing(change))
    }
}

impl std::fmt::Debug for World {
    /// The ids of the wall, never the secret its acts are signed with.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("World").field("wall", &self.wall).field("project", &self.project).field("state", &self.state).finish_non_exhaustive()
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// A project wall founded on `walls`: a wall of definitions whose founding act declares the agent kind and every attribute in
/// `others` (design.md 4.7). The world takes its wall as its project; the project's world, its writer and its sealed declaring act of
/// the agent kind are returned.
///
/// # Errors
/// A refusal of the founding act.
pub async fn project_of(walls: &Walls, world: &mut World, others: &[Uuid]) -> Result<(Writer, World, Declaring), Failure> {
    let mut project = World::new();
    project.state = world.state;
    project.others = others.iter().copied().filter(|attribute| *attribute != world.state).collect();
    let foundation = walls.foundation(Clock::System).await?;
    project.wall = foundation.wall();
    project.project = project.wall;
    let agent_kind = Shelf::<unit::agent::Agent>::of(project.project).declared(AGENT, unit::agent::Agent::new(project.state, "active", Sensitivity::NotSensitive, Access::Open)?)?.1;
    let first = Starting::of_version(&agent_kind)?;
    project.agent = first.unit();
    let mut founding = Founding::new(project.signer()?, String::from("founds the project"), first, &Carried::declared(project.project, &agent_kind, [&project.state_declared()?])?)?.declaring(project.state_declared()?);
    for attribute in &project.others {
        founding = founding.declaring(declaration_of(*attribute)?);
    }
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let (pwriter, outcome) = Box::pin(walls.found(foundation, project.origin_key()?.public(), Command::try_from(founding)?)).await?;
    let Outcome::Applied(done) = outcome else { return Err(Failure::unequal("the outcome of the project's founding act", "Applied", &outcome)) };
    world.project = project.wall;
    let declaring = declared_by(walls, &pwriter, done.transaction(), &sealer_of(pwriter.wall())).await?;
    Ok((pwriter, project, declaring))
}

/// The project declares `version` by an act of its own, applied on its wall; the act as the project's wall sealed it.
///
/// # Errors
/// A refusal of the act; the project's wall did not apply it.
pub async fn declares_version<B: Body>(walls: &Walls, pwriter: &Writer, project: &World, version: &Version<B>) -> Result<Declaring, Failure> {
    let mut command = project.command("declares a kind version")?;
    for fact in Carried::declared(project.project, version, &project.declarations()?)?.facts()? {
        command = command.action_stating(fact);
    }
    let applied = pwriter.apply(command).await;
    let Ok(Outcome::Applied(done)) = applied else { return Err(Failure::unequal("the outcome of the project's act that declares a kind version", "Applied", &applied)) };
    declared_by(walls, pwriter, done.transaction(), &sealer_of(pwriter.wall())).await
}

/// A project wall on a database of its own that declared `attributes`, the first being its state attribute (a fresh one when none is
/// given), and then `versions`, in order, each by an act of its own: the project wall's id and the declaring act of the last version,
/// as the wall sealed it, which a move to that version carries.
///
/// # Errors
/// A refusal of any act; no version given.
pub fn project_declaring<B: Body>(versions: &[&Version<B>], attributes: &[Uuid]) -> Result<(Uuid, Declaring), Failure> {
    run(async {
        let keys = engine::keys::empty();
        let walls = engine_on(&keys).await?;
        let mut world = World::new();
        if let Some(state) = attributes.first() {
            world.state = *state;
        }
        let (pwriter, project, _agent_declared) = project_of(&walls, &mut world, attributes).await?;
        let mut last = None;
        for version in versions {
            last = Some(declares_version(&walls, &pwriter, &project, version).await?);
        }
        Ok((project.project, last.ok_or_else(|| Failure::missing("version for the project to declare", &project.project))?))
    })
}

/// The body of `POST /v1/platform/products/{product}/keys`: a key of `environment` with the role `role`, ordered for `developer`, with the
/// name, the reason and the tag every order states. The one place a test writes the order, so a test names the role its key needs.
#[must_use]
pub fn key_order(developer: &impl std::fmt::Display, environment: &str, role: &str) -> Value {
    json!({
        "developer": developer.to_string(),
        "environment": environment,
        "name": format!("the {environment} {role} key"),
        "reason": format!("signs as {role}"),
        "tag": "service",
        "role": role,
    })
}

/// The portal, as a test holds it: the ids the front shows for its platform wall (the body of `GET /v1/platform`) and the secret the
/// front was started with the public key of (`SREG_PORTAL_KEY`). The one place a test's portal proof of a request is made, through
/// the front's one maker of it (`ProofBody::signed`), so a test that issues or founds a wall does it on the portal's order (ADR 0005:
/// `POST /v1/walls` and a wall's founding take only the portal's proof; design.md 4.7, section 6 step 1, E1), and no harness signs for
/// the portal on its own.
pub struct Portal {
    wall: Uuid,
    origin: Uuid,
    key: Uuid,
    agent: Uuid,
    action: Uuid,
    secret: Vec<u8>,
}

impl std::fmt::Debug for Portal {
    /// The platform wall's id, never the secret the portal signs with.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Portal").field("wall", &self.wall).finish_non_exhaustive()
    }
}

impl Portal {
    /// The portal of the front that showed `platform` (the body of `GET /v1/platform`) and was started with the public key of `secret`.
    ///
    /// # Errors
    /// A field of the platform wall that is missing or is no id.
    pub fn of(platform: &Value, secret: &[u8]) -> Result<Self, Failure> {
        let field = |name: &'static str| -> Result<Uuid, Failure> {
            let text = platform.get(name).and_then(Value::as_str).ok_or_else(|| Failure::missing(name, platform))?;
            Ok(id::parse(text)?)
        };
        Ok(Self { wall: field("wall")?, origin: field("origin")?, key: field("key")?, agent: field("agent")?, action: field("action")?, secret: secret.to_vec() })
    }

    /// The portal of the front that showed `platform`, its secret in the key file `file` that `jowgik keys new` wrote (its `secret`
    /// field, base64, read by the front's one reader of base64, `contract::wire::bytes`).
    ///
    /// # Errors
    /// The file unread or not JSON, its secret missing or not base64; `of`'s errors.
    pub fn of_file(platform: &Value, file: &std::path::Path) -> Result<Self, Failure> {
        let held: Value = serde_json::from_str(&std::fs::read_to_string(file).map_err(|why| Failure::file(file, why))?)?;
        let secret = held.get("secret").and_then(Value::as_str).ok_or_else(|| Failure::missing("secret in the key file", file))?;
        Self::of(platform, &contract::wire::bytes(secret)?)
    }

    /// The portal's place on the platform wall and the key that signs there: what a console needs to sign its platform requests.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret.
    pub fn signing(&self) -> Result<(Place, OriginKey), Failure> {
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret)?;
        Ok((Place::new(self.wall, KeyIds::new(self.origin, self.key, self.agent), self.action), key))
    }

    /// The portal's proof of the request `method` `target` whose body is `body` (none sends no bytes), as the `jowgik-proof` header
    /// carries it, signed now by `ProofBody::signed`.
    ///
    /// # Errors
    /// The key's or the claim's refusal.
    pub fn proof(&self, method: &str, target: &str, body: Option<&Value>) -> Result<Value, Failure> {
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret)?;
        Ok(contract::wire::ProofBody::signed(&key, self.wall, self.agent, self.action, method, target, sent.as_bytes())?)
    }
}
