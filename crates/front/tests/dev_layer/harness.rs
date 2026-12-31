//! What the tests of the developer layer's product and by-name routes stand on: the front's binary started on fresh databases with a head
//! store the test is the sealer of, the portal's signed platform requests, a wall founded the way a developer's `jowgik found` founds
//! it (`contract::founding::Founder`) and the signed requests a developer makes. It keeps the portal's secret, which the `by_name` harness
//! does not (it holds no platform request), so it is its own file: the `by_name` harness is an existing test file.

use base::id::{self, Uuid};
use engine::command::Command;
use action::operation::Operation;
use engine::command::Written;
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

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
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

    /// The reply must be a 200 with this text field: the field's text.
    pub(crate) fn text(&self, field: &str, what: &str) -> Result<String, Failure> {
        if self.status != 200 {
            return Err(Failure::unequal("the status", &200, self).within(what));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text", self).within(field).within(what))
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
            return Err(Failure::unequal("the status of a deploy", &[200, 409], self));
        }
        serde_json::from_value(self.body.clone()).map_err(|why| Failure::from(why).within(self))
    }
}

/// The front's binary, started on fresh databases and a head store read under the key of the sealer this test holds, with the portal's
/// key; it is killed, then its databases dropped, when the test ends.
pub(crate) struct Server {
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
    pub(crate) fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-dev-layer-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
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

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    pub(crate) fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, Failure> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)?.proof(method, path, body)?;
        self.send(method, path, Some(&proof), body)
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

    /// A wall issued by the front in `environment`.
    pub(crate) fn issued(&self, environment: &Environment) -> Result<Uuid, Failure> {
        let issued = self.platform("POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        Ok(id::parse(&issued.text("wall", "a wall issued")?)?)
    }
}

/// A wall of a developer and the key the developer signs with there: the wall, the ids its claims name and the secret.
pub(crate) struct KeyedWall {
    pub(crate) wall: Uuid,
    place: Place,
    secret: Vec<u8>,
}

/// A wall made here and its founding as the wire carries it (`WallBody`), not yet sent.
pub(crate) struct Founding {
    pub(crate) wall: KeyedWall,
    pub(crate) body: Value,
}

impl KeyedWall {
    /// The project's declaring act of its Agent kind as the project's wall sealed it: the sealer signs the project's chain, then the act is
    /// read from the front (`GET /v1/walls/{wall}/kinds/Agent/declaring`).
    pub(crate) fn declaring(server: &Server, project: &Self) -> Result<Declaring, Failure> {
        let _signed = server.seal(project.wall, &Environment::Live)?;
        let proof = ProofBody::shown(&project.proof(Asked::Declaring.named(project.wall, "Agent")?)?);
        let read = server.send("GET", &format!("/v1/walls/{}/kinds/Agent/declaring", project.wall), Some(&proof), None)?;
        let encoded = read.text("encoded", "the project's declaring act")?;
        Ok(Declaring::decode(&contract::wire::bytes(&encoded)?)?)
    }

    /// The founding of the issued `wall` as its own project.
    pub(crate) fn own(wall: Uuid) -> Result<Founding, Failure> {
        Self::made(wall, Founder::of(wall)?)
    }

    /// The founding of the issued `wall` under `project`, whose declaring act of its Agent kind is `declaring`.
    pub(crate) fn under(wall: Uuid, project: &Self, declaring: &Declaring) -> Result<Founding, Failure> {
        Self::made(wall, Founder::under(wall, project.wall, declaring.clone())?)
    }

    /// The wall `wall` and the founding the founder `founder` makes, signed by a first key made here.
    fn made(wall: Uuid, founder: Founder) -> Result<Founding, Failure> {
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let made = Self { wall, place: place.clone(), secret: secret() };
        let command = founder.command(made.signer()?, "founds the wall", &[state::declared(STATE)?])?;
        let ids = place.key();
        let body = json!({
            "wall": wall.to_string(),
            "command": base64(&Command::encode(&command)?),
            "key": {
                "origin": ids.named(&KeyNamed::Origin).to_string(),
                "id": ids.named(&KeyNamed::Id).to_string(),
                "agent": ids.named(&KeyNamed::Agent).to_string(),
                "public": base64(&made.key(&place)?.public().bytes()),
            },
        });
        Ok(Founding { wall: made, body })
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

    /// The proof of a read over `hash`, signed now.
    pub(crate) fn proof(&self, hash: [u8; 32]) -> Result<Received, Failure> {
        self.received(hash, self.place.action())
    }

    /// An act in the developer's own form: the body's exact `text`, signed over its hash for `operation`, posted to this wall.
    pub(crate) fn act_text(&self, server: &Server, text: &str, operation: &Operation) -> Result<Reply, Failure> {
        let hash = Written::hash_of(text.as_bytes())?;
        let proof = ProofBody::shown(&self.received(hash, operation.action()?)?);
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": text, "hash": base64(&hash), "proof": proof})))
    }

    /// The proof of a read over `hash` signed by another secret under this wall's key id: a bad signature.
    pub(crate) fn forged_json(&self, hash: [u8; 32]) -> Result<Value, Failure> {
        let other = Self { wall: self.wall, place: self.place.clone(), secret: secret() };
        Ok(ProofBody::shown(&other.received(hash, self.place.action())?))
    }

    /// The kinds this wall holds, read by its own key.
    pub(crate) fn kinds(&self, server: &Server) -> Result<Reply, Failure> {
        let proof = ProofBody::shown(&self.proof(Asked::Kinds.hash(self.wall)?)?);
        server.send("GET", &format!("/v1/walls/{}/kinds", self.wall), Some(&proof), None)
    }

    /// The signed proof of a read over `hash` as the JSON a request carries, signed by `self`.
    pub(crate) fn proof_json(&self, hash: [u8; 32]) -> Result<Value, Failure> {
        Ok(ProofBody::shown(&self.proof(hash)?))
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

    /// The deploy run until nothing is left to sign, the sealer signing the project's chain after each call: every answer in order. The
    /// run stops at an act the engine refused, which is that answer's `refused`.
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
        Err(Failure::missing("end of the deploy in 8 calls", &answers))
    }
}
