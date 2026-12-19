//! The scene every test that moves a wall to a kind version stands on, made once (SSOT): a project wall founded on a real database,
//! a wall of definitions that declares the attributes its kinds name and each kind version by an act of its own (design.md 4.7: "A
//! developer's kinds are held once, in the project, a wall of definitions with no business data"), and the sealed act by which the
//! project declared a version, as the project's wall sealed it (`declared_by`), which a move to that version carries. No input of the
//! act is random but the ids every wall issues; no row is made by hand.

use crate::{declared_by, shown};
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
use serde_json::Value;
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
/// The runtime could not be built, shown; the future's own error.
pub fn run<T>(future: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        return tokio::task::block_in_place(|| handle.block_on(future));
    }
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).thread_stack_size(32 * 1024 * 1024).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// The key every wall of the scene is anchored to (`engine_on`). Its public key is what the callers read; they never sign
/// with it, so any wall does.
#[must_use]
pub fn sealer() -> ::sealer::signing::Sealer {
    sealer_of(Uuid::nil())
}

/// The sealer of `wall`, which signs the heads of the blocks `wall`'s move carries (`declared_by`).
pub fn sealer_of(wall: Uuid) -> ::sealer::signing::Sealer {
    ::sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// An engine on a database of its own, created and migrated, under the key service `keys`.
///
/// # Errors
/// `DATABASE_URL` unset or without a database name; the database could not be created, connected or migrated, shown.
pub async fn engine_on(keys: &Arc<dyn engine::keys::KeyService>) -> Result<Walls, String> {
    let named = std::env::var("DATABASE_URL").map_err(shown)?;
    let (server, _database) = named.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/{}", format!("scene_{}", id::issue()).replace('-', ""));
    Postgres::create_database(&url).await.map_err(shown)?;
    let service: Arc<dyn engine::keys::KeyService> = keys.clone();
    let sealed = sealer().key();
    let anchor = engine::walls::Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealed)), sealed);
    let walls = Walls::connect(&url, 16, service, anchor).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok(walls)
}

/// The six attributes an act that declares a version states, in the order the engine declares them: the act, the project, the
/// name, the version, the class and the body. Read from the engine's own declarations of them (`Carried::built_in`), so no test
/// restates an id.
///
/// # Errors
/// The engine's refusal of its built-in declarations, or fewer than six of them.
pub fn carried_attributes() -> Result<[Uuid; 6], String> {
    let rows = Carried::built_in(id::issue(), 1).map_err(shown)?;
    let mut attributes = rows.iter().map(|row| row.declaration().attribute());
    let mut next = || attributes.next().ok_or_else(|| String::from("the engine declares fewer than six carried attributes"));
    Ok([next()?, next()?, next()?, next()?, next()?, next()?])
}

/// The attribute `attribute`, a text, as a founding act declares it.
///
/// # Errors
/// The declaration's refusal, shown.
pub fn declaration_of(attribute: Uuid) -> Result<FactDeclaration, String> {
    let any = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
    FactDeclaration::parse(&attribute.to_string(), &any).map_err(shown)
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
            state: base::id::issue(),
            project: id::issue(),
            others: Vec::new(),
            sealed: Mutex::new(BTreeMap::new()),
        }
    }

    /// # Errors
    /// The key's refusal, shown.
    pub fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    /// # Errors
    /// The signer's refusal, shown.
    pub fn signer(&self) -> Result<Signer, String> {
        let trigger = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => trigger,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(format!("key-{trigger}"))).map_err(shown)
    }

    /// # Errors
    /// The command's refusal of the reason, shown.
    pub fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)
    }

    /// The act by which the wall moves to `version`, carrying the sealed act by which the project declared it.
    ///
    /// # Errors
    /// The project declared no such version; a refusal of the act, shown.
    pub fn carries<B: Body>(&self, version: &Version<B>) -> Result<Command, String> {
        let mut command = self.command("carries a kind version")?;
        let declaring = self.sealed.lock().map_err(shown)?.get(&(version.name().to_owned(), version.version())).cloned().ok_or_else(|| format!("the project declared no version {} of {}", version.version(), version.name()))?;
        for fact in Carried::moved(self.project, version, declaring, [&self.state_declared()?]).map_err(shown)?.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The state attribute, a text, as the founding act declares it: the agent kind it founds the wall with names it.
    ///
    /// # Errors
    /// The declaration's refusal, shown.
    pub fn state_declared(&self) -> Result<FactDeclaration, String> {
        declaration_of(self.state)
    }

    /// Every attribute the wall declares, the state first.
    ///
    /// # Errors
    /// The declaration's refusal, shown.
    pub fn declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        std::iter::once(&self.state).chain(&self.others).map(|attribute| declaration_of(*attribute)).collect()
    }

    /// # Errors
    /// The start's or the fact's refusal, shown.
    pub fn listed(&self, kind: &Version<Entity>) -> Result<Starting, String> {
        Ok(Starting::of_version(kind).map_err(shown)?.stating(FactAsk::new(self.state, FactValue::text("open").map_err(shown)?, Stance::Assert)))
    }

    /// # Errors
    /// The start's or the fact's refusal, shown.
    pub fn listed_modded(&self, made: &Mod<Entity>) -> Result<Starting, String> {
        Ok(Starting::of_mod(made).map_err(shown)?.stating(FactAsk::new(self.state, FactValue::text("open").map_err(shown)?, Stance::Assert)))
    }

    /// # Errors
    /// The fact's or the command's refusal, shown.
    pub fn moves(&self, unit: Uuid, to: &str) -> Result<Command, String> {
        let change = Changing::new(unit).stating(FactAsk::new(self.state, FactValue::text(to).map_err(shown)?, Stance::Assert));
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
/// A refusal of the founding act, shown.
pub async fn project_of(walls: &Walls, world: &mut World, others: &[Uuid]) -> Result<(Writer, World, Declaring), String> {
    let mut project = World::new();
    project.state = world.state;
    project.others = others.iter().copied().filter(|attribute| *attribute != world.state).collect();
    let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
    project.wall = foundation.wall();
    project.project = project.wall;
    let agent_kind = Shelf::<unit::agent::Agent>::of(project.project).declared(AGENT, unit::agent::Agent::new(project.state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?).map_err(shown)?.1;
    let first = Starting::of_version(&agent_kind).map_err(shown)?;
    project.agent = first.unit();
    let mut founding = Founding::new(project.signer()?, String::from("founds the project"), first, &Carried::declared(project.project, &agent_kind, [&project.state_declared()?]).map_err(shown)?).map_err(shown)?.declaring(project.state_declared()?);
    for attribute in &project.others {
        founding = founding.declaring(declaration_of(*attribute)?);
    }
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let (pwriter, outcome) = walls.found(foundation, project.origin_key()?.public(), Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
    let Outcome::Applied(done) = outcome else { return Err(format!("the project's founding act: want Applied, got {outcome:?}")) };
    world.project = project.wall;
    let declaring = declared_by(walls, &pwriter, done.transaction(), &sealer_of(pwriter.wall())).await?;
    Ok((pwriter, project, declaring))
}

/// The project declares `version` by an act of its own, applied on its wall; the act as the project's wall sealed it.
///
/// # Errors
/// A refusal of the act, shown; the project's wall did not apply it.
pub async fn declares_version<B: Body>(walls: &Walls, pwriter: &Writer, project: &World, version: &Version<B>) -> Result<Declaring, String> {
    let mut command = project.command("declares a kind version")?;
    for fact in Carried::declared(project.project, version, &project.declarations()?).map_err(shown)?.facts().map_err(shown)? {
        command = command.action_stating(fact);
    }
    let applied = pwriter.apply(command).await;
    let Ok(Outcome::Applied(done)) = applied else { return Err(format!("the project declares a kind version: want Applied, got {applied:?}")) };
    declared_by(walls, pwriter, done.transaction(), &sealer_of(pwriter.wall())).await
}

/// A project wall on a database of its own that declared `attributes`, the first being its state attribute (a fresh one when none is
/// given), and then `versions`, in order, each by an act of its own: the project wall's id and the declaring act of the last version,
/// as the wall sealed it, which a move to that version carries.
///
/// # Errors
/// A refusal of any act, shown; no version given.
pub fn project_declaring<B: Body>(versions: &[&Version<B>], attributes: &[Uuid]) -> Result<(Uuid, Declaring), String> {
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
        Ok((project.project, last.ok_or_else(|| String::from("the project declared no version"))?))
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
    /// A field of the platform wall that is missing or is no id, shown.
    pub fn of(platform: &Value, secret: &[u8]) -> Result<Self, String> {
        let field = |name: &str| -> Result<Uuid, String> {
            let text = platform.get(name).and_then(Value::as_str).ok_or_else(|| format!("the platform wall shows no {name}: {platform}"))?;
            id::parse(text).map_err(shown)
        };
        Ok(Self { wall: field("wall")?, origin: field("origin")?, key: field("key")?, agent: field("agent")?, action: field("action")?, secret: secret.to_vec() })
    }

    /// The portal of the front that showed `platform`, its secret in the key file `file` that `jowgik keys new` wrote (its `secret`
    /// field, base64, read by the front's one reader of base64, `contract::wire::bytes`).
    ///
    /// # Errors
    /// The file unread or not JSON, its secret missing or not base64, shown; `of`'s errors.
    pub fn of_file(platform: &Value, file: &std::path::Path) -> Result<Self, String> {
        let held: Value = serde_json::from_str(&std::fs::read_to_string(file).map_err(shown)?).map_err(shown)?;
        let secret = held.get("secret").and_then(Value::as_str).ok_or_else(|| format!("the key file {} holds no secret", file.display()))?;
        Self::of(platform, &contract::wire::bytes(secret).map_err(shown)?)
    }

    /// The portal's place on the platform wall and the key that signs there: what a console needs to sign its platform requests.
    ///
    /// # Errors
    /// The trigger unit's refusal of the secret, shown.
    pub fn signing(&self) -> Result<(Place, OriginKey), String> {
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)?;
        Ok((Place::new(self.wall, KeyIds::new(self.origin, self.key, self.agent), self.action), key))
    }

    /// The portal's proof of the request `method` `target` whose body is `body` (none sends no bytes), as the `jowgik-proof` header
    /// carries it, signed now by `ProofBody::signed`.
    ///
    /// # Errors
    /// The key's or the claim's refusal, shown.
    pub fn proof(&self, method: &str, target: &str, body: Option<&Value>) -> Result<Value, String> {
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)?;
        contract::wire::ProofBody::signed(&key, self.wall, self.agent, self.action, method, target, sent.as_bytes()).map_err(shown)
    }
}
