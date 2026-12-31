//! What the rollback's checks stand on: the front's binary on fresh databases with a head store the test is the sealer of, the portal's signed
//! platform requests, a product whose three walls the front founded, and the developer's key, which drives a deploy and signs reads. It holds
//! the portal's secret, as `crates/front/tests/keys` does, and is its own file for the same reason: a test crate shares no file with another.

use base::id::{self, Uuid};
use contract::definitions::Definitions;
use contract::names::Names;
use contract::place::{KeyIds, Place};
use contract::refusal::Refusal;
use contract::wire::{Asked, Environment, Factor, ProofBody, base64};
use engine::command::Command;
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer, Target};
use serve::keys::Secret;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use support::project::key_order;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::OriginKey;

/// How long before now a second factor was passed, in microseconds: a second.
const JUST_NOW: i64 = 1_000_000;

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in.
fn front_binary() -> Result<std::path::PathBuf, Failure> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, Failure>> = std::sync::OnceLock::new();
    let built = || {
        let mut build = std::process::Command::new(env!("CARGO"));
        let _args = build.args(["build", "--locked", "-p", "front", "--bins"]).current_dir(env!("CARGO_MANIFEST_DIR"));
        if !cfg!(debug_assertions) {
            let _release = build.arg("--release");
        }
        let status = build.status()?;
        if !status.success() {
            return Err(Failure::missing("built binary of the front", &status));
        }
        let exe = std::env::current_exe()?;
        let dir = exe.parent().and_then(std::path::Path::parent).ok_or_else(|| Failure::missing("target folder of the test binary", &exe))?;
        Ok(dir.join("sreg-front"))
    };
    match BUILT.get_or_init(built) {
        Ok(binary) => Ok(binary.clone()),
        Err(why) => Err(Failure::missing("built binary of the front", why)),
    }
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Value,
}

impl Reply {
    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The field `name` of a reply that is a 200.
    pub(crate) fn field(&self, name: &str) -> Result<&Value, Failure> {
        if self.status != 200 {
            return Err(Failure::unequal("the status", &200, self).within(name));
        }
        self.body.get(name).ok_or_else(|| Failure::missing("field", self).within(name))
    }

    /// The id under `name` of a reply that is a 200.
    fn id(&self, name: &str) -> Result<Uuid, Failure> {
        Ok(id::parse(self.field(name)?.as_str().ok_or_else(|| Failure::missing("text of an id", self).within(name))?)?)
    }
}

/// The front's binary on fresh databases; it is killed, then its databases dropped, when the test ends.
struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    portal: Vec<u8>,
    /// Held so it is dropped with the front.
    _sandbox: Database,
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
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-rollback-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, _sandbox: sandbox, live, keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect(&self.address)?;
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            let header = format!("jowgik-proof: {proof}\r\n");
            request.push_str(&header);
        }
        request.push_str("\r\n");
        request.push_str(&sent);
        stream.write_all(request.as_bytes())?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| Failure::missing("head", &reply))?;
        let status = head.split(' ').nth(1).ok_or_else(|| Failure::missing("status", head))?.parse::<u16>()?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| Failure::from(why).within(text))? })
    }

    /// The portal as it signs on the platform wall.
    fn portal(&self) -> Result<support::project::Portal, Failure> {
        support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)
    }

    /// A platform request signed by the portal.
    fn platform(&self, path: &str, body: &Value) -> Result<Reply, Failure> {
        let proof = self.portal()?.proof("POST", path, Some(body))?;
        self.send("POST", path, Some(&proof), Some(body))
    }

    /// The portal's word that a second factor was passed a second ago, for an act on `wall`.
    fn factor(&self, wall: Uuid) -> Result<Value, Failure> {
        let at = id::micros(id::issue())?.checked_sub(JUST_NOW).ok_or_else(|| Failure::overflow("a time just before now"))?;
        let (place, key) = self.portal()?.signing()?;
        let made = id::issue();
        let received = Claim::new(&key, |name| place.named(made, &name), Factor::hash(wall, at)?, Custom::Absent)?.sign(&key)?;
        Ok(json!({"at": at, "proof": ProofBody::shown(&received)}))
    }

    /// A wall issued by the front in `environment`.
    fn issued(&self, environment: &Environment) -> Result<Uuid, Failure> {
        self.platform("/v1/walls", &json!({"environment": environment}))?.id("wall")
    }

    /// The chain of `wall`, which the live database holds as every project's, signed by the sealer this test is.
    fn seal(&self, wall: Uuid) -> Result<(), Failure> {
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
            let walls = Walls::connect(self.live.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer.seal_log(chain, &mut store).await? {
                Outcome::Signed(_written) => Ok(()),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }
}

/// A wall and the agent the developer's key signs as there.
#[derive(Debug, Clone)]
struct Where {
    wall: Uuid,
    agent: Uuid,
}

/// The developer's key of one environment: its secret, and where it signs on the project wall and on the environment's.
pub(crate) struct Developer {
    secret: Secret,
    project: Where,
    wall: Where,
    target: Target,
}

impl Developer {
    /// The key of the secret `text`, for the environment `target`, its places asked of the front.
    fn of(server: &Server, text: &str, target: Target) -> Result<Self, Failure> {
        let secret = Secret::parse(text)?;
        let place = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), secret.key()), id::issue());
        let (key, made) = (secret.signing(secret.key())?, id::issue());
        let received = Claim::new(&key, |name| place.named(made, &name), Asked::Place.hash(secret.key())?, Custom::Absent)?.sign(&key)?;
        let placed = server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&ProofBody::shown(&received)), None)?;
        let at = |field: &str| -> Result<Where, Failure> {
            let named = Reply { status: 200, body: placed.field(field)?.clone() };
            Ok(Where { wall: named.id("wall")?, agent: named.id("agent")? })
        };
        let (project, wall) = (at("project")?, at("environment_wall")?);
        Ok(Self { secret, project, wall, target })
    }

    fn place(&self, at: &Where) -> Place {
        Place::new(at.wall, KeyIds::new(self.secret.origin(), self.secret.key(), at.agent), id::issue())
    }

    /// The claim at `at` over `hash`, signed now.
    fn proof(&self, at: &Where, hash: [u8; 32]) -> Result<Received, Failure> {
        let key = self.secret.signing(at.agent)?;
        let (place, made) = (self.place(at), id::issue());
        Ok(Claim::new(&key, |name| place.named(made, &name), hash, Custom::Absent)?.sign(&key)?)
    }

    /// Where the key signs on `wall`, the project or its environment's.
    fn at(&self, wall: Uuid) -> &Where {
        if wall == self.project.wall { &self.project } else { &self.wall }
    }

    /// The signer of one command on `wall`.
    pub(crate) fn signer(&self, wall: Uuid) -> Result<Signer, Refusal> {
        let at = self.at(wall);
        self.place(at).signer(self.secret.signing(at.agent)?, id::issue())
    }
}

/// A product whose project wall, sandbox wall and live wall the front founded, and the developer's keys of each environment: one that
/// deploys and one that reads, as no predefined role does both (design.md section 8).
pub(crate) struct Product {
    server: Server,
    id: Uuid,
    pub(crate) project: Uuid,
    pub(crate) sandbox: Developer,
    pub(crate) production: Developer,
    sandbox_reader: Developer,
    production_reader: Developer,
}

impl Product {
    pub(crate) fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let started = server.platform("/v1/platform/developer", &json!({"account": "dev@example.test", "organization": "Notes Inc"}))?;
        let (developer, organization) = (started.id("developer")?, started.id("organization")?);
        let project = server.issued(&Environment::Live)?;
        let creation = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "project": {"wall": project.to_string()}, "second_factor": server.factor(project)?});
        let created = server.platform("/v1/platform/products", &creation)?;
        let product = created.id("product")?;
        server.seal(project)?;
        let sandbox = server.issued(&Environment::Sandbox)?;
        let _joined = server.platform(&format!("/v1/platform/products/{product}/members"), &json!({"developer": developer.to_string(), "sandbox": {"wall": sandbox.to_string()}}))?.id("sandbox_wall")?;
        let live = server.issued(&Environment::Live)?;
        let founding = json!({"developer": developer.to_string(), "live": {"wall": live.to_string()}, "second_factor": server.factor(live)?});
        let _founded = server.platform(&format!("/v1/platform/products/{product}/live"), &founding)?.id("live_wall")?;
        let key = |which: &str, role: &str, target: Target| -> Result<Developer, Failure> {
            let made = server.platform(&format!("/v1/platform/products/{product}/keys"), &key_order(&developer, which, role))?;
            let text = made.field("secret")?.as_str().ok_or_else(|| Failure::missing("secret of the key", which))?;
            Developer::of(&server, text, target)
        };
        let (sandbox, production) = (key("sandbox", "deploy", Target::Sandbox)?, key("production", "deploy", Target::Production)?);
        let (sandbox_reader, production_reader) = (key("sandbox", "read", Target::Sandbox)?, key("production", "read", Target::Production)?);
        Ok(Self { server, id: product, project, sandbox, production, sandbox_reader, production_reader })
    }

    /// The project's chain signed by the sealer.
    pub(crate) fn seal(&self) -> Result<(), Failure> {
        self.server.seal(self.project)
    }

    /// The administration's order of a rollback, for `reason`.
    pub(crate) fn rolls_back(&self, reason: &str) -> Result<Reply, Failure> {
        self.server.platform(&format!("/v1/platform/products/{}/admin/rollback", self.id), &json!({"reason": reason}))
    }

    /// One call of the deploy route by `developer`, carrying `acts` and stating `reason`, none as a caller written before it was asked.
    pub(crate) fn calls(&self, developer: &Developer, definitions: &str, reason: Option<&str>, acts: &[(Uuid, Command)]) -> Result<Reply, Failure> {
        let proof = |at: &Where| developer.proof(at, Deploy::asked(at.wall, &developer.target)?);
        let (project, wall) = (proof(&developer.project)?, proof(&developer.wall)?);
        let body = match reason {
            Some(reason) => Deploy::request_for(reason, definitions, &developer.target, developer.wall.wall, (&project, &wall), acts)?,
            None => Deploy::request(definitions, &developer.target, developer.wall.wall, &project, &wall, acts)?,
        };
        self.server.send("POST", &format!("/v1/walls/{}/deploy", self.project), None, Some(&body))
    }

    /// The deploy of `definitions` by `developer` run to its end, the sealer signing the project's chain after each call.
    pub(crate) fn deploys(&self, developer: &Developer, definitions: &str, reason: Option<&str>) -> Result<(), Failure> {
        let compiled = Definitions::parse(definitions)?.compile(&Names::of(self.project), definitions)?;
        let mut acts: Vec<(Uuid, Command)> = Vec::new();
        for _round in 0_u8..8_u8 {
            let reply = self.calls(developer, definitions, reason, &acts)?;
            let answer: DeployAnswer = serde_json::from_value(reply.body.clone()).map_err(|why| Failure::from(why).within(&reply))?;
            self.seal()?;
            if answer.refused().is_some() {
                return Err(Failure::unequal("the deploy", "nothing refused", &answer));
            }
            if answer.done() {
                return Ok(());
            }
            acts = answer.signed(&compiled, |wall| developer.signer(wall))?;
        }
        Err(Failure::missing("end of the deploy in 8 calls", definitions))
    }

    /// The signed read `GET /v1/walls/{wall}/{what}` under `asked`, by the reading key of `developer`'s environment.
    pub(crate) fn reads(&self, developer: &Developer, wall: Uuid, what: &str, asked: &Asked) -> Result<Reply, Failure> {
        let target = format!("/v1/walls/{wall}/{what}");
        let reader = match developer.target {
            Target::Sandbox => &self.sandbox_reader,
            Target::Production => &self.production_reader,
        };
        let proof = reader.proof(reader.at(wall),asked.clone().request(wall, "GET", &target, b"")?)?;
        self.server.send("GET", &target, Some(&ProofBody::shown(&proof)), None)
    }
}

impl Developer {
    /// The wall of the key's environment.
    pub(crate) const fn environment(&self) -> Uuid {
        self.wall.wall
    }
}
