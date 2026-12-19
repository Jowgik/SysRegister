//! What the tests of the fact names stand on: the front's binary started on fresh databases with a head store the test is the sealer of, a
//! project wall and a sandbox wall under it founded the way a developer's `jowgik found` founds them, the signed requests a developer
//! makes, and the sealer's signing of a wall's chain, which the deploy waits for. It holds only what these tests use, so it is a file of
//! its own: the by_name harness is an existing test file and holds more.

use base::id::{self, Uuid};
use engine::command::{Command, Written};
use engine::keys::{KeyService, KeyStore};
use engine::kind_rules::declaring::Declaring;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use contract::definitions::{Compiled, Definitions};
use serve::deploy::{Deploy, DeployAnswer, Target};
use contract::founding::Founder;
use contract::names::Names;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::{Asked, Environment, ProofBody, base64};
use action::operation::Operation;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

/// A refusal or a failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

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
    /// The reply must be an applied act: its transaction.
    pub(crate) fn applied(&self, what: &str) -> Result<Uuid, String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| format!("{what}: no transaction in {self:?}")).and_then(|text| id::parse(text).map_err(shown))
        } else {
            Err(format!("{what}: want applied, got {self:?}"))
        }
    }

    /// The units an applied act made a version of.
    pub(crate) fn units(&self) -> Result<Vec<Uuid>, String> {
        let listed = self.body.get("units").and_then(Value::as_array).ok_or_else(|| format!("no units in {self:?}"))?;
        listed.iter().map(|each| each.as_str().ok_or_else(|| format!("a unit is no text in {self:?}")).and_then(|text| id::parse(text).map_err(shown))).collect()
    }

    /// The reply read as a deploy's answer: 200, or 409 with the act that was refused.
    pub(crate) fn deployed(&self) -> Result<DeployAnswer, String> {
        if self.status != 200 && self.status != 409 {
            return Err(format!("a deploy: want 200 or 409, got {self:?}"));
        }
        serde_json::from_value(self.body.clone()).map_err(|why| format!("a deploy's answer is not its type ({why}): {self:?}"))
    }
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

impl Server {
    pub(crate) fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-fact-names-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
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
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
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

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5): its blocks read through a second engine, each head written once.
    pub(crate) fn seal(&self, wall: Uuid, environment: Environment) -> Result<usize, String> {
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
}

/// A wall of a developer and the key the developer signs with there: the wall, the ids its claims name and the secret.
pub(crate) struct Wall {
    pub(crate) wall: Uuid,
    place: Place,
    secret: Vec<u8>,
}

impl Wall {
    /// A wall issued by the front in `environment` and founded by a first key made here, as `jowgik found` founds it: its own project.
    pub(crate) fn found(server: &Server, environment: Environment) -> Result<Self, String> {
        Self::founded(server, environment, |wall| Founder::of(wall).map_err(shown))
    }

    /// A wall issued in `environment` and founded under `project`, a wall founded already: the sealer signs the project's chain, the
    /// project's declaring act of its Agent kind is read from the front, and the new wall's founding moves to that kind carrying it.
    pub(crate) fn found_under(server: &Server, environment: Environment, project: &Self) -> Result<Self, String> {
        let _signed = server.seal(project.wall, Environment::Live)?;
        let proof = ProofBody::shown(&project.proof(Asked::Declaring.named(project.wall, "Agent").map_err(shown)?)?);
        let read = server.send("GET", &format!("/v1/walls/{}/kinds/Agent/declaring", project.wall), Some(&proof), None)?;
        let encoded = read.body.get("encoded").and_then(Value::as_str).ok_or_else(|| format!("no encoded declaring act in {read:?}"))?;
        let declaring = Declaring::decode(&contract::wire::bytes(encoded).map_err(shown)?).map_err(shown)?;
        Self::founded(server, environment, |wall| Founder::under(wall, project.wall, declaring.clone()).map_err(shown))
    }

    /// A wall issued in `environment`, founded by the founder `make` gives for it.
    fn founded(server: &Server, environment: Environment, make: impl FnOnce(Uuid) -> Result<Founder, String>) -> Result<Self, String> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": environment});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| format!("no wall in {issued:?}"))?).map_err(shown)?;
        let founder = make(wall)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let made = Self { wall, place: place.clone(), secret: secret() };
        let command = founder.command(made.signer()?, "founds the wall", &[state::declared(STATE).map_err(shown)?]).map_err(shown)?;
        let ids = place.key();
        let body = json!({
            "command": base64(&Command::encode(&command).map_err(shown)?),
            "key": {
                "origin": ids.named(KeyNamed::Origin).to_string(),
                "id": ids.named(KeyNamed::Id).to_string(),
                "agent": ids.named(KeyNamed::Agent).to_string(),
                "public": base64(&made.key(&place)?.public().bytes()),
            },
        });
        let target = format!("/v1/walls/{wall}/founding");
        let founded = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        let _transaction = founded.applied("the founding act")?;
        Ok(made)
    }

    /// The private key that signs at `place`.
    fn key(&self, place: &Place) -> Result<OriginKey, String> {
        let ids = place.key();
        OriginKey::new(|named| ids.named(named), &self.secret).map_err(shown)
    }

    /// The signer of one command of this wall.
    pub(crate) fn signer(&self) -> Result<Signer, String> {
        self.place.signer(self.key(&self.place)?, id::issue()).map_err(shown)
    }

    /// The claim over `hash` at this wall under `action`, signed now by the wall's key.
    fn received(&self, hash: [u8; 32], action: Uuid) -> Result<Received, String> {
        let place = Place::new(self.wall, self.place.key(), action);
        let key = self.key(&place)?;
        let made = id::issue();
        Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)
    }

    /// The proof of a read over `hash`, signed now.
    pub(crate) fn proof(&self, hash: [u8; 32]) -> Result<Received, String> {
        self.received(hash, self.place.action())
    }

    /// An act in the developer's own form: `body`'s exact text, signed over its hash for `operation`, posted to this wall.
    pub(crate) fn act_body(&self, server: &Server, body: &Value, operation: Operation) -> Result<Reply, String> {
        let text = body.to_string();
        let hash = Written::hash_of(text.as_bytes()).map_err(shown)?;
        let proof = ProofBody::shown(&self.received(hash, operation.action().map_err(shown)?)?);
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": text, "hash": base64(&hash), "proof": proof})))
    }

    /// The kinds this wall holds, read by its own key.
    pub(crate) fn kinds(&self, server: &Server) -> Result<Reply, String> {
        let proof = ProofBody::shown(&self.proof(Asked::Kinds.hash(self.wall).map_err(shown)?)?);
        server.send("GET", &format!("/v1/walls/{}/kinds", self.wall), Some(&proof), None)
    }

    /// The units of the kind `kind` of this wall as the wall lists them, read by its own key.
    pub(crate) fn listed(&self, server: &Server, kind: &str) -> Result<Reply, String> {
        let proof = ProofBody::shown(&self.proof(Asked::Units.named(self.wall, kind).map_err(shown)?)?);
        server.send("GET", &format!("/v1/walls/{}/units?kind={kind}", self.wall), Some(&proof), None)
    }

    /// `unit` read by the names `names` as the project `project` gives them, by this wall's own key.
    pub(crate) fn named(&self, server: &Server, project: Uuid, unit: Uuid, names: &[&str]) -> Result<Reply, String> {
        let asked: Vec<String> = names.iter().map(|name| String::from(*name)).collect();
        let proof = ProofBody::shown(&self.proof(Asked::Looked.listing(unit, &asked).map_err(shown)?)?);
        server.send("POST", &format!("/v1/walls/{}/units/{unit}/named", self.wall), None, Some(&json!({"project": project.to_string(), "names": asked, "proof": proof})))
    }

    /// The versions of `unit` of this wall, read by its own key.
    pub(crate) fn versions(&self, server: &Server, unit: Uuid) -> Result<Reply, String> {
        let proof = ProofBody::shown(&self.proof(Asked::Versions.hash(unit).map_err(shown)?)?);
        server.send("GET", &format!("/v1/walls/{}/units/{unit}/versions", self.wall), Some(&proof), None)
    }
}

/// One deploy of a file to a wall of a project, driven as `jowgik deploy` drives it.
pub(crate) struct Deployer<'a> {
    pub(crate) server: &'a Server,
    pub(crate) project: &'a Wall,
    pub(crate) wall: &'a Wall,
}

impl Deployer<'_> {
    /// One call of the deploy route, carrying `acts`.
    fn call(&self, definitions: &str, acts: &[(Uuid, Command)]) -> Result<Reply, String> {
        let asked = |wall: &Wall| Deploy::asked(wall.wall, Target::Sandbox).map_err(shown);
        let body = Deploy::request(definitions, Target::Sandbox, self.wall.wall, &self.project.proof(asked(self.project)?)?, &self.wall.proof(asked(self.wall)?)?, acts).map_err(shown)?;
        self.server.send("POST", &format!("/v1/walls/{}/deploy", self.project.wall), None, Some(&body))
    }

    /// The signer of the wall `wall`, which is the project or the wall moved.
    fn signer_of(&self, wall: Uuid) -> Result<Signer, contract::refusal::Refusal> {
        let held = if wall == self.project.wall { self.project } else { self.wall };
        held.signer().map_err(|_unsigned| contract::refusal::Refusal::StepUnknown)
    }

    /// The deploy run until nothing is left to sign, the sealer signing the project's chain after each call: every answer in order.
    pub(crate) fn run(&self, definitions: &str) -> Result<Vec<DeployAnswer>, String> {
        let compiled: Compiled = Definitions::parse(definitions).map_err(shown)?.compile(&Names::of(self.project.wall), definitions).map_err(shown)?;
        let mut answers = Vec::new();
        let mut acts: Vec<(Uuid, Command)> = Vec::new();
        for _round in 0..8 {
            let answer = self.call(definitions, &acts)?.deployed()?;
            let _signed = self.server.seal(self.project.wall, Environment::Live)?;
            let finished = answer.done() || answer.refused().is_some();
            acts = if finished { Vec::new() } else { answer.signed(&compiled, |wall| self.signer_of(wall)).map_err(shown)? };
            answers.push(answer);
            if finished {
                return Ok(answers);
            }
        }
        Err(format!("the deploy did not finish in 8 calls: {answers:?}"))
    }
}
