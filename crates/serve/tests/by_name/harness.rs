//! What the tests of the developer layer stand on: the front's binary started on fresh databases with a head store the test is the sealer
//! of, a wall founded the way a developer's `jowgik found` founds it (`contract::founding::Founder`), the signed requests a developer makes,
//! and the sealer's signing of a wall's chain, which the deploy waits for between a project's declaration and a wall's move.

use action::operation::Operation;
use base::id::{self, Uuid};
use engine::command::{Command, Written};
use engine::keys::{KeyService, KeyStore};
use engine::kind_rules::declaring::Declaring;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use serve::deploy::{Deploy, DeployAnswer, Target};
use contract::definitions::{Compiled, Definitions};
use contract::founding::Founder;
use contract::names::Names;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::{Asked, Environment, ProofBody, base64};
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

/// The front's binary, started on fresh databases and a head store read under the key of the sealer this test holds; it is killed, then
/// its databases dropped, when the test ends.
pub(crate) struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    /// The secret the front's portal key is of: the portal's proof of a request is made with it (`support::project::Portal`).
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

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Value,
}

impl Reply {
    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(Failure::unequal("the refusal", &(status, code), self).within(what))
        }
    }

    /// The reply must be an applied act: its transaction.
    pub(crate) fn applied(&self, what: &str) -> Result<Uuid, Failure> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| Failure::missing("transaction", self).within(what)).and_then(|text| Ok(id::parse(text)?))
        } else {
            Err(Failure::unequal("the outcome", "applied", self).within(what))
        }
    }

    /// The units an applied act made a version of.
    pub(crate) fn units(&self) -> Result<Vec<Uuid>, Failure> {
        let listed = self.body.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", self))?;
        listed.iter().map(|each| each.as_str().ok_or_else(|| Failure::missing("text of a unit", self)).and_then(|text| Ok(id::parse(text)?))).collect()
    }

    /// The reply read as a deploy's answer: 200, or 409 with the act that was refused.
    pub(crate) fn deployed(&self) -> Result<DeployAnswer, Failure> {
        if self.status != 200 && self.status != 409 {
            return Err(Failure::unequal("the status of a deploy, one of these", &(200, 409), self));
        }
        serde_json::from_value(self.body.clone()).map_err(|why| Failure::from(why).within(self))
    }
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in: the binary stays in the `front`
/// package, and this crate's tests speak to it over the wire.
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

impl Server {
    pub(crate) fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-by-name-{}.key", id::issue()));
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
        Ok(Self { child, address, sealer_key, portal, sandbox, live, keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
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

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5): its blocks read through a second engine, each head written once.
    pub(crate) fn seal(&self, wall: Uuid, environment: &Environment) -> Result<usize, Failure> {
        let url = match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        };
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
            let walls = Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer.seal_log(chain, &mut store).await? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }
}

/// A wall of a developer and the key the developer signs with there: the wall, the ids its claims name and the secret.
pub(crate) struct KeyedWall {
    pub(crate) wall: Uuid,
    place: Place,
    secret: Vec<u8>,
    pub(crate) environment: Environment,
}

impl KeyedWall {
    /// A wall issued by the front in `environment` and founded by a first key made here, as `jowgik found` founds it: its own project.
    pub(crate) fn found(server: &Server, environment: &Environment) -> Result<Self, Failure> {
        Self::founded(server, environment, |wall| Ok(Founder::of(wall)?))
    }

    /// A wall issued in `environment` and founded under `project`, a wall founded already: the sealer signs the project's chain, the
    /// project's declaring act of its Agent kind is read from the front (`GET /v1/walls/{wall}/kinds/Agent/declaring`), and the new
    /// wall's founding moves to that kind carrying it.
    pub(crate) fn found_under(server: &Server, environment: &Environment, project: &Self) -> Result<Self, Failure> {
        let _signed = server.seal(project.wall, &Environment::Live)?;
        let proof = ProofBody::shown(&project.proof(Asked::Declaring.named(project.wall, "Agent")?)?);
        let read = server.send("GET", &format!("/v1/walls/{}/kinds/Agent/declaring", project.wall), Some(&proof), None)?;
        let encoded = read.body.get("encoded").and_then(Value::as_str).ok_or_else(|| Failure::missing("encoded declaring act", &read))?;
        let declaring = Declaring::decode(&contract::wire::bytes(encoded)?)?;
        Self::founded(server, environment, |wall| Ok(Founder::under(wall, project.wall, declaring.clone())?))
    }

    /// A wall issued in `environment`, founded by the founder `founder_of` gives for it.
    fn founded(server: &Server, environment: &Environment, founder_of: impl FnOnce(Uuid) -> Result<Founder, Failure>) -> Result<Self, Failure> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": environment});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?;
        let founder = founder_of(wall)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let made = Self { wall, place: place.clone(), secret: secret(), environment: environment.clone() };
        let command = founder.command(made.signer()?, "founds the wall", &[state::declared(STATE)?])?;
        let ids = place.key();
        let body = json!({
            "command": base64(&Command::encode(&command)?),
            "key": {
                "origin": ids.named(&KeyNamed::Origin).to_string(),
                "id": ids.named(&KeyNamed::Id).to_string(),
                "agent": ids.named(&KeyNamed::Agent).to_string(),
                "public": base64(&made.key(&place)?.public().bytes()),
            },
        });
        let target = format!("/v1/walls/{wall}/founding");
        let answer = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        let _transaction = answer.applied("the founding act")?;
        Ok(made)
    }

    /// The private key that signs at `place`.
    fn key(&self, place: &Place) -> Result<OriginKey, Failure> {
        let ids = place.key();
        Ok(OriginKey::new(|named| ids.named(named), &self.secret)?)
    }

    /// The signer of one command of this wall.
    pub(crate) fn signer(&self) -> Result<Signer, Failure> {
        Ok(self.place.signer(self.key(&self.place)?, id::issue())?)
    }

    /// The claim over `hash` at this wall under `action`, signed now by the wall's key.
    fn received(&self, hash: [u8; 32], action: Uuid) -> Result<Received, Failure> {
        let place = Place::new(self.wall, self.place.key(), action);
        let key = self.key(&place)?;
        let made = id::issue();
        Ok(Claim::new(&key, |name| place.named(made, &name), hash, Custom::Absent)?.sign(&key)?)
    }

    /// The claim over `hash` at this wall under `action` with the custom key `custom`, signed now by the wall's key.
    fn received_with(&self, hash: [u8; 32], action: Uuid, custom: Custom) -> Result<Received, Failure> {
        let place = Place::new(self.wall, self.place.key(), action);
        let key = self.key(&place)?;
        let made = id::issue();
        Ok(Claim::new(&key, |name| place.named(made, &name), hash, custom)?.sign(&key)?)
    }

    /// The proof of a read over `hash`, signed now.
    pub(crate) fn proof(&self, hash: [u8; 32]) -> Result<Received, Failure> {
        self.received(hash, self.place.action())
    }

    /// The proof of a read over `hash` signed by another secret under this wall's key id: a bad signature.
    pub(crate) fn forged(&self, hash: [u8; 32]) -> Result<Received, Failure> {
        let other = Self { wall: self.wall, place: self.place.clone(), secret: secret(), environment: self.environment.clone() };
        other.received(hash, self.place.action())
    }

    /// An act in the developer's own form: `body`'s exact text, signed over its hash for `operation`, posted to this wall.
    pub(crate) fn act_body(&self, server: &Server, body: &Value, operation: &Operation) -> Result<Reply, Failure> {
        let text = body.to_string();
        let hash = Written::hash_of(text.as_bytes())?;
        let proof = ProofBody::shown(&self.received(hash, operation.action()?)?);
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": text, "hash": base64(&hash), "proof": proof})))
    }

    /// An act in the developer's own form under a custom key: a retry with the same key and the same body answers the recorded outcome.
    pub(crate) fn act_body_with_key(&self, server: &Server, body: &Value, operation: &Operation, custom: Custom) -> Result<Reply, Failure> {
        let text = body.to_string();
        let hash = Written::hash_of(text.as_bytes())?;
        let proof = ProofBody::shown(&self.received_with(hash, operation.action()?, custom)?);
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": text, "hash": base64(&hash), "proof": proof})))
    }

    /// The kinds this wall holds, read by its own key.
    pub(crate) fn kinds(&self, server: &Server) -> Result<Reply, Failure> {
        let proof = ProofBody::shown(&self.proof(Asked::Kinds.hash(self.wall)?)?);
        server.send("GET", &format!("/v1/walls/{}/kinds", self.wall), Some(&proof), None)
    }
}

impl KeyedWall {
    /// The reply to a founding of a wall issued in `environment` whose command is signed by this test's key while the key it registers is
    /// another's: the engine cannot prove the founding act, so it is not applied.
    pub(crate) fn found_unproven(server: &Server, environment: Environment) -> Result<Reply, Failure> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": environment});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?;
        let founder = Founder::of(wall)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let made = Self { wall, place: place.clone(), secret: secret(), environment: environment.clone() };
        let command = founder.command(made.signer()?, "founds the wall", &[state::declared(STATE)?])?;
        let other = Self { wall, place: place.clone(), secret: secret(), environment };
        let ids = place.key();
        let body = json!({
            "command": base64(&Command::encode(&command)?),
            "key": {
                "origin": ids.named(&KeyNamed::Origin).to_string(),
                "id": ids.named(&KeyNamed::Id).to_string(),
                "agent": ids.named(&KeyNamed::Agent).to_string(),
                "public": base64(&other.key(&place)?.public().bytes()),
            },
        });
        let target = format!("/v1/walls/{wall}/founding");
        server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))
    }
}

/// One deploy of a file to a wall of a project, driven as `jowgik deploy` drives it.
pub(crate) struct Deployer<'a> {
    pub(crate) server: &'a Server,
    pub(crate) project: &'a KeyedWall,
    pub(crate) wall: &'a KeyedWall,
    pub(crate) target: Target,
}

impl Deployer<'_> {
    /// One call of the deploy route, carrying `acts`.
    pub(crate) fn call(&self, definitions: &str, acts: &[(Uuid, Command)]) -> Result<Reply, Failure> {
        let asked = |wall: &KeyedWall| Deploy::asked(wall.wall, &self.target);
        let body = Deploy::request(definitions, &self.target,self.wall.wall, &self.project.proof(asked(self.project)?)?, &self.wall.proof(asked(self.wall)?)?, acts)?;
        self.server.send("POST", &format!("/v1/walls/{}/deploy", self.project.wall), None, Some(&body))
    }

    /// The signer of the wall `wall`, which is the project or the wall moved.
    fn signer_of(&self, wall: Uuid) -> Result<Signer, contract::refusal::Refusal> {
        let held = if wall == self.project.wall { self.project } else { self.wall };
        held.signer().map_err(|_unsigned| contract::refusal::Refusal::StepUnknown)
    }

    /// The deploy run until nothing is left to sign, the sealer signing the project's chain after each call, as a developer's command
    /// runs it: every answer in order. The run stops at an act the engine refused, which is that answer's `refused`.
    pub(crate) fn run(&self, definitions: &str) -> Result<Vec<DeployAnswer>, Failure> {
        let compiled: Compiled = Definitions::parse(definitions)?.compile(&Names::of(self.project.wall), definitions)?;
        let mut answers = Vec::new();
        let mut acts: Vec<(Uuid, Command)> = Vec::new();
        for _round in 0_u8..8_u8 {
            let answer = self.call(definitions, &acts)?.deployed()?;
            let _signed = self.server.seal(self.project.wall, &Environment::Live)?;
            let finished = answer.done() || answer.refused().is_some();
            acts = if finished { Vec::new() } else { answer.signed(&compiled, |wall| self.signer_of(wall))? };
            answers.push(answer);
            if finished {
                return Ok(answers);
            }
        }
        Err(Failure::missing("end of the deploy within 8 calls", &answers))
    }
}
