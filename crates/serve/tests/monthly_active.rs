//! The usage route's `monthlyActiveUsers` over real HTTP (defect 112; ADR 0008): the distinct agents that signed an applied act on a
//! product's live walls in the current UTC month, read from the record itself. Two agents acting count 2, one agent acting twice counts 1,
//! and an act on the product's sandbox and a refused act count 0; a sandbox wall of the product answers the product's live count. Each
//! usage read's time is printed, and the front prints the rows it read. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

use action::operation::Operation;
use base::id::{self, Uuid};
use contract::answer::MONTHLY_ACTIVE_SOURCE;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::State;
use contract::wire::{Asked, Environment, ProofBody, base64};
use engine::command::{Command, NewGrant, Starting};
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use serve::keys::Secret;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use trigger::claim::{Claim, Custom, Signer};
use trigger::key::OriginKey;

/// The route of the products.
const PRODUCTS: &str = "/v1/platform/products";

/// A refusal or a failure as the text a test returns.
fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in: the binary stays in the `front`
/// package, and this crate's tests speak to it over the wire.
fn front_binary() -> Result<std::path::PathBuf, String> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, String>> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let mut build = std::process::Command::new(env!("CARGO"));
            let _args = build.args(["build", "--locked", "-p", "front", "--bins"]).current_dir(env!("CARGO_MANIFEST_DIR"));
            if !cfg!(debug_assertions) {
                let _release = build.arg("--release");
            }
            let status = build.status().map_err(shown)?;
            if !status.success() {
                return Err(format!("the front's binary was not built: {status}"));
            }
            let exe = std::env::current_exe().map_err(shown)?;
            let dir = exe.parent().and_then(std::path::Path::parent).ok_or_else(|| String::from("the test binary has no target folder"))?;
            Ok(dir.join("sreg-front"))
        })
        .clone()
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    /// The reply must be a 200 with this text field: the field's text.
    fn text(&self, field: &str, what: &str) -> Result<String, String> {
        if self.status != 200 {
            return Err(format!("{what}: want 200, got {self:?}"));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("{what}: no text {field} in {self:?}"))
    }

    /// The reply must be an applied act.
    fn applied(&self, what: &str) -> Result<(), String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {self:?}")) }
    }

    /// The reply must be a refused act the engine recorded: a 409 that names its transaction.
    fn refused_recorded(&self, what: &str) -> Result<(), String> {
        if self.status == 409 && self.body.get("transaction").and_then(Value::as_str).is_some() { Ok(()) } else { Err(format!("{what}: want a recorded refusal, got {self:?}")) }
    }
}

/// The front's binary, started on fresh databases and a head store read under the key of the sealer this test is, with the portal's key;
/// it is killed, then its databases dropped, when the test ends.
struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    portal: Vec<u8>,
    sandbox: Database,
    live: Database,
    keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_file(&self.sealer_key);
    }
}

impl Server {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-monthly-active-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, sandbox, live, keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(&sent);
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))? })
    }

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)?.proof(method, path, body)?;
        self.send(method, path, Some(&proof), body)
    }

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5), so a wall can be founded under it.
    fn seal(&self, wall: Uuid, environment: Environment) -> Result<usize, String> {
        let url = match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        };
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await.map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let walls = Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let reopened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let chain = walls.stored_chain(opened.writer().map_err(shown)?).await.map_err(shown)?;
            match sealer.seal_log(chain, &mut store).await.map_err(shown)? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(format!("the sealer withheld the chain of {wall}: {report:?}")),
            }
        })
    }

    /// A wall issued by the front in `environment`.
    fn issued(&self, environment: Environment) -> Result<Uuid, String> {
        let issued = self.platform("POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        id::parse(&issued.text("wall", "a wall issued")?).map_err(shown)
    }

    /// The command applied, refused or answered on `wall`: the front's answer.
    fn act(&self, wall: Uuid, command: &Command) -> Result<Reply, String> {
        self.send("POST", &format!("/v1/walls/{wall}/acts"), None, Some(&json!({"command": base64(&Command::encode(command).map_err(shown)?)})))
    }
}

/// A wall and the agent a key's claims name there.
#[derive(Debug, Clone)]
struct Where {
    wall: Uuid,
    agent: Uuid,
}

impl Where {
    /// A place the front's answer names: an object of `wall` and `agent`.
    fn of(named: &Value) -> Result<Self, String> {
        let field = |name: &str| -> Result<Uuid, String> { named.get(name).and_then(Value::as_str).ok_or_else(|| format!("no {name} in {named}")).and_then(|text| id::parse(text).map_err(shown)) };
        Ok(Self { wall: field("wall")?, agent: field("agent")? })
    }
}

/// Whose seed a key signs with: a secret the front showed, or a seed drawn here.
enum Seed {
    /// A secret the front showed once.
    Shown(Secret),
    /// A seed drawn here.
    Drawn(Vec<u8>),
}

/// A key that signs acts and reads: its origin, its id and its seed.
struct Key {
    origin: Uuid,
    id: Uuid,
    seed: Seed,
}

impl Key {
    /// The key of a secret the front showed, and where it signs on its environment's wall, its place asked of the front.
    fn placed(server: &Server, text: &str) -> Result<(Self, Where), String> {
        let secret = Secret::parse(text).map_err(shown)?;
        let key = Self { origin: secret.origin(), id: secret.key(), seed: Seed::Shown(secret) };
        let ask = Where { wall: key.wall_of_secret()?, agent: key.id };
        let made = id::issue();
        let place = key.place(ask.clone());
        let signing = key.origin_key(ask)?;
        let hash = Asked::Place.hash(key.id).map_err(shown)?;
        let received = Claim::new(&signing, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&signing).map_err(shown)?;
        let placed = server.send("GET", &format!("/v1/keys/{}/place", key.id), Some(&ProofBody::shown(&received)), None)?;
        if placed.status != 200 {
            return Err(format!("the key's place: {placed:?}"));
        }
        let at = Where::of(placed.body.get("environment_wall").ok_or_else(|| format!("no environment wall in {placed:?}"))?)?;
        Ok((key, at))
    }

    /// The wall a shown secret names.
    fn wall_of_secret(&self) -> Result<Uuid, String> {
        match &self.seed {
            Seed::Shown(secret) => Ok(secret.wall()),
            Seed::Drawn(_seed) => Err(String::from("a drawn key names no wall of a secret")),
        }
    }

    /// The place of this key at `at`, under a fresh action.
    fn place(&self, at: Where) -> Place {
        Place::new(at.wall, KeyIds::new(self.origin, self.id, at.agent), id::issue())
    }

    /// The signing key at `at`.
    fn origin_key(&self, at: Where) -> Result<OriginKey, String> {
        match &self.seed {
            Seed::Shown(secret) => secret.signing(at.agent).map_err(shown),
            Seed::Drawn(seed) => {
                let place = self.place(at);
                OriginKey::new(|named| place.key().named(named), seed).map_err(shown)
            }
        }
    }

    /// The signer of one command at `at`.
    fn signer(&self, at: Where) -> Result<Signer, String> {
        self.place(at.clone()).signer(self.origin_key(at)?, id::issue()).map_err(shown)
    }

    /// A unit of the project's Agent kind started at `at`, signed by this key: the front's answer.
    fn starts(&self, server: &Server, at: Where, project: Uuid) -> Result<Reply, String> {
        let command = Command::new(self.signer(at.clone())?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(agent_start(project)?);
        server.act(at.wall, &command)
    }

    /// A new agent at `at`, started by this key, with a key drawn here begun for it and, when `granted`, a grant of Start: the new key and
    /// where it signs.
    fn new_agent(&self, server: &Server, at: Where, project: Uuid, granted: bool) -> Result<(Self, Where), String> {
        let starting = agent_start(project)?;
        let theirs = Where { wall: at.wall, agent: starting.unit() };
        let started = Command::new(self.signer(at.clone())?, String::from("starts an agent"), Vec::new()).map_err(shown)?.starting(starting.clone());
        server.act(at.wall, &started)?.applied("the new agent started")?;
        let key = Self { origin: id::issue(), id: id::issue(), seed: Seed::Drawn(secret()) };
        let begun = Command::new(self.signer(at.clone())?, String::from("begins the agent's key"), Vec::new()).map_err(shown)?.beginning_key(key.origin_key(theirs.clone())?.public());
        server.act(at.wall, &begun)?.applied("the new agent's key begun")?;
        if granted {
            let grant = Command::new(self.signer(at.clone())?, String::from("grants the agent Start"), Vec::new()).map_err(shown)?.creating_grant(&NewGrant::new(Operation::Start, &starting)).map_err(shown)?;
            server.act(at.wall, &grant)?.applied("the new agent granted Start")?;
        }
        Ok((key, theirs))
    }

    /// The `monthlyActiveUsers` meter of the usage read of `at.wall`, signed by this key: its value, after its status and source are
    /// checked. The read's time is printed.
    fn active(&self, server: &Server, at: Where) -> Result<u64, String> {
        let made = id::issue();
        let place = self.place(at.clone());
        let signing = self.origin_key(at.clone())?;
        let hash = Asked::Usage.hash(at.wall).map_err(shown)?;
        let received = Claim::new(&signing, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&signing).map_err(shown)?;
        let began = std::time::Instant::now();
        let reply = server.send("GET", &format!("/v1/walls/{}/usage", at.wall), Some(&ProofBody::shown(&received)), None)?;
        eprintln!("monthly active test: the usage read of wall {} took {} us", at.wall, began.elapsed().as_micros());
        if reply.status != 200 {
            return Err(format!("the usage read of {}: want 200, got {reply:?}", at.wall));
        }
        let meter = reply.body.get("monthlyActiveUsers").ok_or_else(|| format!("no monthlyActiveUsers in {reply:?}"))?;
        let held = |name: &str| meter.get(name).and_then(Value::as_str);
        if held("status") != Some("measured") || held("unit") != Some("count") || held("source") != Some(MONTHLY_ACTIVE_SOURCE) {
            return Err(format!("monthlyActiveUsers: want a measured count from {MONTHLY_ACTIVE_SOURCE}, got {meter:?}"));
        }
        meter.get("value").and_then(Value::as_u64).ok_or_else(|| format!("monthlyActiveUsers: no count in {meter:?}"))
    }
}

/// A unit of the project's Agent kind, active.
fn agent_start(project: Uuid) -> Result<Starting, String> {
    Ok(Starting::of_version(&Founder::agent_kind(project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?))
}

/// A product whose walls the front founded: its project wall, the live wall its production key signs at and the owner's sandbox wall its
/// sandbox key signs at.
struct Scene {
    server: Server,
    project: Uuid,
    production: Key,
    live: Where,
    sandbox: Key,
    test: Where,
}

impl Scene {
    /// A developer and their organization started, a product of it with no key sent, so the front founds its project wall, then its
    /// sandbox wall and its live wall under the sealed project.
    fn made() -> Result<Self, String> {
        let server = Server::start()?;
        let (developer, organization) = (id::issue(), id::issue());
        let body = json!({"account": "dev@example.test", "organization": "Notes Inc", "carried": {"developer": developer.to_string(), "organization": organization.to_string()}});
        let _started = server.platform("POST", "/v1/platform/developer", Some(&body))?.text("developer", "the developer started")?;
        let (product, project) = (id::issue(), server.issued(Environment::Live)?);
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "product": product.to_string(), "project": {"wall": project.to_string()}});
        let created = server.platform("POST", PRODUCTS, Some(&body))?;
        let shown_secret = |which: &str| -> Result<String, String> {
            created.body.get("keys").and_then(|keys| keys.get(which)).and_then(|key| key.get("secret")).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no secret of the {which} key in {created:?}"))
        };
        let (sandbox_secret, production_secret) = (shown_secret("sandbox")?, shown_secret("production")?);
        let _signed = server.seal(project, Environment::Live)?;
        let joined = json!({"developer": developer.to_string(), "sandbox": {"wall": server.issued(Environment::Sandbox)?.to_string()}});
        let _sandbox = server.platform("POST", &format!("{PRODUCTS}/{product}/members"), Some(&joined))?.text("sandbox_wall", "the sandbox wall founded")?;
        let _signed = server.seal(project, Environment::Live)?;
        let lived = json!({"developer": developer.to_string(), "live": {"wall": server.issued(Environment::Live)?.to_string()}});
        let _live = server.platform("POST", &format!("{PRODUCTS}/{product}/live"), Some(&lived))?.text("live_wall", "the live wall founded")?;
        let (production, live) = Key::placed(&server, &production_secret)?;
        let (sandbox, test) = Key::placed(&server, &sandbox_secret)?;
        Ok(Self { server, project, production, live, sandbox, test })
    }

    /// The live count read on the live wall and on the sandbox wall, which must agree: the one count.
    fn active(&self) -> Result<u64, String> {
        let live = self.production.active(&self.server, self.live.clone())?;
        let sandbox = self.sandbox.active(&self.server, self.test.clone())?;
        if live == sandbox { Ok(live) } else { Err(format!("the sandbox wall answers {sandbox} and the live wall {live}: want the product's one live count")) }
    }
}

/// The count after must be the count before and `more`.
fn grew(before: u64, after: u64, more: u64, what: &str) -> Result<(), String> {
    if before.checked_add(more) == Some(after) { Ok(()) } else { Err(format!("{what}: want {before} and {more}, got {after}")) }
}

/// Two agents that each sign an applied act on the product's live wall in the month count two more.
#[test]
fn correct_two_agents_acting_in_the_month_count_two() -> Result<(), String> {
    let scene = Scene::made()?;
    let (first, first_at) = scene.production.new_agent(&scene.server, scene.live.clone(), scene.project, true)?;
    let (second, second_at) = scene.production.new_agent(&scene.server, scene.live.clone(), scene.project, true)?;
    let before = scene.active()?;
    first.starts(&scene.server, first_at, scene.project)?.applied("the first agent's act")?;
    second.starts(&scene.server, second_at, scene.project)?.applied("the second agent's act")?;
    grew(before, scene.active()?, 2, "two agents acting")
}

/// One agent that signs two applied acts on the product's live wall in the month counts one more.
#[test]
fn correct_one_agent_acting_twice_counts_one() -> Result<(), String> {
    let scene = Scene::made()?;
    let (agent, at) = scene.production.new_agent(&scene.server, scene.live.clone(), scene.project, true)?;
    let before = scene.active()?;
    agent.starts(&scene.server, at.clone(), scene.project)?.applied("the agent's first act")?;
    agent.starts(&scene.server, at, scene.project)?.applied("the agent's second act")?;
    grew(before, scene.active()?, 1, "one agent acting twice")
}

/// An agent's applied act on the product's sandbox wall and another agent's act the live wall refused and recorded count nothing.
#[test]
fn isolation_a_sandbox_act_and_a_refused_act_count_nothing() -> Result<(), String> {
    let scene = Scene::made()?;
    let (tester, tested_at) = scene.sandbox.new_agent(&scene.server, scene.test.clone(), scene.project, true)?;
    let (ungranted, ungranted_at) = scene.production.new_agent(&scene.server, scene.live.clone(), scene.project, false)?;
    let before = scene.active()?;
    tester.starts(&scene.server, tested_at, scene.project)?.applied("the agent's act on the sandbox")?;
    ungranted.starts(&scene.server, ungranted_at, scene.project)?.refused_recorded("the ungranted agent's act on the live wall")?;
    grew(before, scene.active()?, 0, "a sandbox act and a refused act")
}
