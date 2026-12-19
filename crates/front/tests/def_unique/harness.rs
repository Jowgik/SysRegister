//! What the tests of the unique facts stand on: the front's binary started on fresh databases and the head store this run names, and a
//! client that founds a project wall and, under it, the business wall it starts units on, and acts through the developer's signed JSON
//! body. It holds only what these tests use, so it is a file of its own: a test crate shares no file with another. The project's place and
//! secret are kept, so a test can declare its kinds in the project and move the wall to them (`Client::project`, `Client::moved`). Tests
//! use no assert macro (clippy.toml): each returns `Result<(), String>`.

use action::operation::Operation;
use base::id::{self, Uuid};
use engine::command::{Command, Written};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use contract::place::Place;
use contract::wire::{Environment, ProofBody};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use test_units::wall::{STATE, shown};
use trigger::claim::{Claim, Custom, Named as ClaimNamed, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::{Body, Version};

#[path = "../common/mod.rs"]
mod common;
#[path = "../common/declared.rs"]
mod declared;
#[path = "../common/posted.rs"]
mod posted;
#[path = "../common/sealed.rs"]
mod sealed;

/// The front's binary, started on fresh databases; it is killed, then its databases dropped, when the test ends.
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
    /// Whether the reply is an applied act.
    pub(crate) fn is_applied(&self) -> bool {
        self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied")
    }

    /// The reply must be an applied act: its transaction is returned.
    pub(crate) fn applied(&self, what: &str) -> Result<Uuid, String> {
        if self.is_applied() {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| format!("{what}: no transaction in {self:?}")).and_then(|text| id::parse(text).map_err(shown))
        } else {
            Err(format!("{what}: want applied, got {self:?}"))
        }
    }

    /// Whether the reply is an act the engine refused with this code: `refused` when the act is new, `repeated` when the same act was
    /// refused before and the engine answers with the refusal it recorded first (ADR 0005 section 5).
    pub(crate) fn is_refused(&self, code: &str) -> bool {
        let outcome = self.body.get("outcome").and_then(Value::as_str);
        (outcome == Some("refused") || outcome == Some("repeated")) && self.status == 409 && self.body.get("code").and_then(Value::as_str) == Some(code)
    }

    /// The reply must be an act the engine refused with this code, recorded: never applied.
    pub(crate) fn refused(&self, code: &str, what: &str) -> Result<(), String> {
        if self.is_refused(code) { Ok(()) } else { Err(format!("{what}: want the engine's refusal {code}, got {self:?}")) }
    }

    /// The units an applied act made a version of.
    pub(crate) fn units(&self) -> Result<Vec<Uuid>, String> {
        let listed = self.body.get("units").and_then(Value::as_array).ok_or_else(|| format!("no units in {self:?}"))?;
        listed.iter().map(|each| each.as_str().ok_or_else(|| format!("a unit is no text in {self:?}")).and_then(|text| id::parse(text).map_err(shown))).collect()
    }
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

impl Server {
    pub(crate) fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-def-unique-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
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
}

impl sealed::Front for Server {
    fn exchange(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), String> {
        let reply = self.send(method, path, proof, body)?;
        Ok((reply.status, reply.body))
    }

    fn database(&self, environment: Environment) -> &str {
        match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        }
    }

    fn keys(&self) -> &str {
        self.keys.url()
    }

    fn portal(&self) -> &[u8] {
        &self.portal
    }
}

/// A developer's side of a wall: the business wall its acts start units on, the project wall that holds its kinds, and the key each signs by.
pub(crate) struct Client {
    pub(crate) wall: Uuid,
    /// The project wall the business wall belongs to and holds its kinds: where a developer's kinds are declared (design.md 4.7).
    project: Place,
    project_secret: Vec<u8>,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: Uuid,
    secret: Vec<u8>,
}

impl Client {
    fn origin_key(&self, secret: &[u8]) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, secret).map_err(shown)
    }

    fn signer(&self) -> Result<Signer, String> {
        let custom = format!("key-{}", id::issue());
        let named = |name: ClaimNamed| match name {
            ClaimNamed::Wall => self.wall,
            ClaimNamed::Id => id::issue(),
            ClaimNamed::Agent => self.agent,
            ClaimNamed::Action => self.action,
        };
        Signer::new(self.origin_key(&self.secret)?, named, Custom::Key(custom)).map_err(shown)
    }

    /// The project wall the business wall holds its kinds from.
    pub(crate) fn project(&self) -> Uuid {
        self.project.wall()
    }

    /// A project wall founded in the live database, its Agent kind's declaring act sealed and read, and a business wall issued in the
    /// sandbox and founded under it by this client's first key (`common`): the project's place and secret are kept so a test can declare
    /// its kinds in the project and move the wall to them.
    pub(crate) fn found(server: &Server) -> Result<Self, String> {
        let (project, _answered) = posted::found(server, Environment::Live, STATE, common::Placing::Itself)?;
        let declaring = sealed::declaring_of(server, Environment::Live, &project.place, &project.secret)?;
        let held = common::Project::of(project.place.wall(), declaring);
        let (wall, _answered) = posted::found(server, Environment::Sandbox, STATE, common::Placing::Under(&held))?;
        if wall.project != project.place.wall() {
            return Err(format!("the business wall belongs to {}, not to the project {}", wall.project, project.place.wall()));
        }
        let ids = wall.place.key();
        Ok(Self {
            wall: wall.place.wall(),
            project: project.place,
            project_secret: project.secret,
            origin: ids.named(KeyNamed::Origin),
            agent: ids.named(KeyNamed::Agent),
            action: wall.place.action(),
            key: ids.named(KeyNamed::Id),
            secret: wall.secret,
        })
    }

    /// An act on the business wall, in the developer's own form: `body`'s exact text, signed over its hash for `operation`, sent as it is.
    pub(crate) fn act_body(&self, server: &Server, body: &Value, operation: Operation) -> Result<Reply, String> {
        self.send_body(server, self.wall, &self.secret, body, operation)
    }

    /// An act on the project wall, in the developer's own form, signed by the project's key: where a developer's kinds are declared
    /// (design.md 4.7: "A developer's kinds are held once, in the project").
    pub(crate) fn act_project(&self, server: &Server, body: &Value, operation: Operation) -> Result<Reply, String> {
        self.send_body(server, self.project.wall(), &self.project_secret, body, operation)
    }

    /// `body`'s exact text, signed over its hash for `operation` by the key `secret` makes, posted to `wall`'s acts route.
    fn send_body(&self, server: &Server, wall: Uuid, secret: &[u8], body: &Value, operation: Operation) -> Result<Reply, String> {
        let text = body.to_string();
        let hash = Written::hash_of(text.as_bytes()).map_err(shown)?;
        let key = if wall == self.wall { self.origin_key(secret)? } else { common::key_of(&self.project, secret)? };
        let made = id::issue();
        let action = operation.action().map_err(shown)?;
        let ids = self.project.key();
        let named = |name: ClaimNamed| match name {
            ClaimNamed::Wall => wall,
            ClaimNamed::Id => made,
            ClaimNamed::Agent => if wall == self.wall { self.agent } else { ids.named(KeyNamed::Agent) },
            ClaimNamed::Action => action,
        };
        let received = Claim::new(&key, named, hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        let proof = ProofBody::shown(&received);
        server.send("POST", &format!("/v1/walls/{wall}/acts"), None, Some(&json!({"body": text, "hash": contract::wire::base64(&hash), "proof": proof})))
    }

    /// The project's chain is signed by the sealer this test is, so the project's declaring act of a kind can be read.
    pub(crate) fn seal_project(&self, server: &Server) -> Result<(), String> {
        let _written = sealed::seal(server, self.project.wall(), Environment::Live)?;
        Ok(())
    }

    /// The declaring act of the project's kind named `kind`, as the project's wall sealed it.
    pub(crate) fn declaring_of(&self, server: &Server, kind: &str) -> Result<Declaring, String> {
        declared::declaring_read(server, &self.project, &self.project_secret, kind)
    }

    /// The business wall moves to the kind version `carried` holds, by an act in the old form: the transaction of the move.
    pub(crate) fn moved(&self, server: &Server, reason: &str, carried: &Carried) -> Result<Uuid, String> {
        let mut command = Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)?;
        for fact in carried.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        let bytes = Command::encode(&command).map_err(shown)?;
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"command": contract::wire::base64(&bytes)})))?.applied(reason)
    }
}

/// A body that asks for nothing: its reason and every part present, empty.
pub(crate) fn body(reason: &str) -> Value {
    json!({
        "reason": reason,
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
    })
}

/// `body` with the part `part` set to `value`.
pub(crate) fn with(mut body: Value, part: &str, value: Value) -> Result<Value, String> {
    let _earlier = body.as_object_mut().ok_or_else(|| String::from("a body is an object"))?.insert(String::from(part), value);
    Ok(body)
}

/// A text value as the body writes it.
pub(crate) fn text(value: &str) -> Value {
    json!({"type": "text", "value": value})
}

/// A kind version as a body declares it: its class, name, version and the class's body bytes.
pub(crate) fn declared_kind<B: Body>(version: &Version<B>) -> Value {
    json!({"class": version.class().number(), "name": version.name(), "version": version.version(), "body": version.encoded()})
}

/// A fact declaration of `attribute`, as a body declares it: a text of one to forty letters and spaces.
pub(crate) fn fact_declared(attribute: Uuid) -> Value {
    json!({"fact": {"attribute": attribute.to_string(), "required": false, "limits": {"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": "any"}}})
}
