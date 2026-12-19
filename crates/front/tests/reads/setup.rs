//! What every module of this program stands on, made once: the front's binary started on fresh databases and the head store's MinIO
//! this run names, a client that founds a wall through the old form and acts through the developer's signed JSON body, and the signed
//! reads of the read routes. A scene is the wall the reads are asked of: the kinds Note (two versions, a state, a sensitive fact, a
//! step, a rule), Circle (a count rule) and Quick note (an operation), units of them, a unit with three versions, and a node whose
//! members joined and left. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::command::{Command, Starting, Written};
use engine::command::{FactAsk, NewGrant};
use engine::grant::{Clause, Clauses};
use record::fact::Stance;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, Environment, ProofBody};
use node::link::{Beginning, Named};
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value as RuleValue;
use record::start::Under;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use test_units::wall::{STATE, shown, widest};
use trigger::claim::{Claim, Custom, Named as ClaimNamed, Signer};
use trigger::key::PublicKey;
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::{Bound, Operation as OperationKind, ParameterType};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Body, Shelf, Version};

#[path = "../common/mod.rs"]
mod common;
#[path = "../common/declared.rs"]
mod declared;
#[path = "../common/posted.rs"]
mod posted;
#[path = "../common/sealed.rs"]
mod sealed;

/// The kind of units the scene reads.
pub(crate) const NOTE: &str = "Note";
/// The kind of nodes the scene reads.
pub(crate) const CIRCLE: &str = "Circle";
/// The operation kind of the scene.
pub(crate) const QUICK: &str = "Quick note";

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
    /// The reply must be an applied act: its transaction is returned.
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

    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(format!("{what}: want {status} {code}, got {self:?}"))
        }
    }

    /// The reply must be a read answered: its body.
    pub(crate) fn answered(&self, what: &str) -> Result<&Value, String> {
        if self.status == 200 { Ok(&self.body) } else { Err(format!("{what}: want 200, got {self:?}")) }
    }
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// `text` percent-encoded as a path segment: the wire holds a kind's name encoded, so a name with a space is one segment.
fn escaped(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b'.' || byte == b'~' { String::from(char::from(byte)) } else { format!("%{byte:02X}") }).collect()
}

impl Server {
    pub(crate) fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-reads-{}.key", id::issue()));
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

/// The Agent kind of the project `project`, which every wall of it carries: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    common::agent_kind(STATE, None, project)
}

/// A developer's side of a wall: its id, the project it belongs to, the origin and agent its keys belong to and the key it signs with.
pub(crate) struct Client {
    pub(crate) wall: Uuid,
    pub(crate) project: Uuid,
    pub(crate) origin: Uuid,
    pub(crate) agent: Uuid,
    pub(crate) action: Uuid,
    pub(crate) key: Uuid,
    pub(crate) secret: Vec<u8>,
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

    /// A client of the wall `founded` made, whose first key signs for it.
    fn of(founded: common::Founded) -> Self {
        let common::Founded { place, secret, project } = founded;
        let ids = place.key();
        Self { wall: place.wall(), project, origin: ids.named(KeyNamed::Origin), agent: ids.named(KeyNamed::Agent), action: place.action(), key: ids.named(KeyNamed::Id), secret }
    }

    /// Where this client's key signs: its wall, its keys and its action.
    fn place(&self) -> Place {
        Place::new(self.wall, KeyIds::new(self.origin, self.key, self.agent), self.action)
    }

    /// The declaring act of the project wall's kind named `kind`, read from the front, its name percent-encoded in the path (a name
    /// with a space is one segment): the project's chain is sealed first (`seal`).
    pub(crate) fn declaring(&self, server: &Server, kind: &str) -> Result<Declaring, String> {
        let wall = self.wall;
        let ask = Asked::Declaring.named(wall, kind).map_err(shown)?;
        let proof = self.proof_of(&self.secret, wall, ask, self.action)?;
        let reply = server.send("GET", &format!("/v1/walls/{wall}/kinds/{}/declaring", escaped(kind)), Some(&proof), None)?;
        let read = reply.answered("the declaring act")?;
        let encoded = read.get("encoded").and_then(Value::as_str).ok_or_else(|| format!("no encoded declaring act in {reply:?}"))?;
        Declaring::decode(&contract::wire::bytes(encoded).map_err(shown)?).map_err(shown)
    }

    /// The wall moves to the kind version `carried` holds, by an act in the old form: the transaction of the move.
    pub(crate) fn moved(&self, server: &Server, reason: &str, carried: &Carried) -> Result<Uuid, String> {
        self.act_command(server, reason, carried.facts().map_err(shown)?)?.applied(reason)
    }

    /// The project wall's chain is sealed (`sealed::seal`), so the declaring acts of its kinds can be read.
    pub(crate) fn seal(&self, server: &Server) -> Result<(), String> {
        let _written = sealed::seal(server, self.wall, Environment::Live)?;
        Ok(())
    }

    /// A project wall founded in the live database by a first key of its own (`common`): the wall of definitions the scene's kinds are
    /// declared in, the walls under it moving to them.
    pub(crate) fn found_project(server: &Server) -> Result<Self, String> {
        let (founded, _answered) = posted::found(server, Environment::Live, STATE, common::Placing::Itself)?;
        Ok(Self::of(founded))
    }

    /// A project wall founded (`found_project`) and its Agent kind's declaring act, sealed: the project and what a wall under it is
    /// founded with.
    fn found_sealed_project(server: &Server) -> Result<(Self, common::Project), String> {
        let project = Self::found_project(server)?;
        let declaring = sealed::declaring_of(server, Environment::Live, &project.place(), &project.secret)?;
        let held = common::Project::of(project.wall, declaring);
        Ok((project, held))
    }

    /// A wall issued by the front in the sandbox and founded under the project `held` by this client's first key, which holds each
    /// operation as `grant` gives it.
    fn found_under(server: &Server, held: &common::Project, grant: impl Fn(engine::command::Founding, Operation) -> engine::command::Founding) -> Result<Self, String> {
        let (founded, status, body) = posted::post_granting(server, Environment::Sandbox, STATE, common::Placing::Under(held), None, grant)?;
        let _transaction = Reply { status, body }.applied("the founding act")?;
        Ok(Self::of(founded))
    }

    /// A wall issued by the front in the sandbox and founded under `project`, whose Agent kind's declaring act is `agent`, by this
    /// client's first key, which holds each operation openly: a business wall of the project a test declares its kinds in.
    pub(crate) fn found_under_project(server: &Server, project: &Self, agent: Declaring) -> Result<Self, String> {
        Self::found_under(server, &common::Project::of(project.wall, agent), common::open)
    }

    /// A wall issued by the front in the sandbox and founded by this client's first key, under a project of its own that is founded and
    /// sealed first (`common`).
    pub(crate) fn found(server: &Server) -> Result<Self, String> {
        let (_project, held) = Self::found_sealed_project(server)?;
        Self::found_under(server, &held, common::open)?.restated(server)
    }

    /// This client's first agent states its start state once, by the developer's body.
    ///
    /// The first agent's start state is not a stored fact row by design, so it is stated once here: a read of its own facts has a row to
    /// return, which `read_grant` asks.
    fn restated(self, server: &Server) -> Result<Self, String> {
        let body = crate::setup::body;
        let restated = with(body("restates the agent's state"), "changes", json!([{"target": {"unit": self.agent.to_string()}, "facts": [{"attribute": STATE.to_string(), "value": text("active"), "stance": "assert"}]}]))?;
        let _state = self.act_body(server, &restated, Operation::State)?.applied("the agent's state restated")?;
        Ok(self)
    }

    /// A wall founded as `found`, the same but for the `Read` grant: its first agent holds every other operation and no read grant.
    /// It repeats `found` rather than narrowing it, because an existing test file that loses a line needs a founder ruling.
    pub(crate) fn found_without_read(server: &Server) -> Result<Self, String> {
        let (_project, held) = Self::found_sealed_project(server)?;
        Self::found_under(server, &held, |founding, operation| if operation == Operation::Read { founding } else { founding.granting(operation) })
    }

    /// The proof of a claim over `hash` naming `wall` and `action`, signed now by the client's key with `secret`.
    fn proof_of(&self, secret: &[u8], wall: Uuid, hash: [u8; 32], action: Uuid) -> Result<Value, String> {
        let key = self.origin_key(secret)?;
        let made = id::issue();
        let named = |name: ClaimNamed| match name {
            ClaimNamed::Wall => wall,
            ClaimNamed::Id => made,
            ClaimNamed::Agent => self.agent,
            ClaimNamed::Action => action,
        };
        let received = Claim::new(&key, named, hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(ProofBody::shown(&received))
    }

    /// An act in the developer's own form: `body`'s exact text, signed over its hash for `operation`, sent as it is.
    pub(crate) fn act_body(&self, server: &Server, body: &Value, operation: Operation) -> Result<Reply, String> {
        let text = body.to_string();
        let hash = Written::hash_of(text.as_bytes()).map_err(shown)?;
        let proof = self.proof_of(&self.secret, self.wall, hash, operation.action().map_err(shown)?)?;
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": text, "hash": contract::wire::base64(&hash), "proof": proof})))
    }

    /// An act in the old form: the command, signed by this client's key, as its stored bytes.
    pub(crate) fn act_command(&self, server: &Server, reason: &str, facts: Vec<engine::command::ActFact>) -> Result<Reply, String> {
        let mut command = Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)?;
        for fact in facts {
            command = command.action_stating(fact);
        }
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"command": contract::wire::base64(&Command::encode(&command).map_err(shown)?)})))
    }

    /// The read `ask`, signed by this client's key, its claim naming the wall of the ask: a wall this client's key does not belong to is
    /// read by an ask of that wall.
    pub(crate) fn get(&self, server: &Server, ask: &Ask) -> Result<Reply, String> {
        let proof = self.proof_of(&self.secret, ask.wall, ask.hash, self.action)?;
        server.send("GET", &ask.path, Some(&proof), None)
    }

    /// The read `ask` signed by another secret under this client's key id: a bad signature.
    pub(crate) fn forged(&self, server: &Server, ask: &Ask) -> Result<Reply, String> {
        let proof = self.proof_of(&secret(), ask.wall, ask.hash, self.action)?;
        server.send("GET", &ask.path, Some(&proof), None)
    }

    /// The facts `unit` holds now, by the front's first read route.
    pub(crate) fn facts(&self, server: &Server, unit: Uuid) -> Result<Reply, String> {
        let proof = self.proof_of(&self.secret, self.wall, Asked::Facts.hash(unit).map_err(shown)?, self.action)?;
        server.send("POST", &format!("/v1/walls/{}/reads", self.wall), None, Some(&json!({"unit": unit.to_string(), "proof": proof})))
    }
}

/// A read as a client asks it: the wall it is asked of, the path it is sent to and the hash its claim signs.
pub(crate) struct Ask {
    wall: Uuid,
    path: String,
    hash: [u8; 32],
}

impl Ask {
    /// The read of `wall` sent to `path` whose claim signs `hash`.
    pub(crate) fn signing(wall: Uuid, path: String, hash: [u8; 32]) -> Self {
        Self { wall, path, hash }
    }

    /// The read `asked` of the id `target`, at `route` under the wall's path.
    pub(crate) fn of(wall: Uuid, route: &str, asked: Asked, target: Uuid) -> Result<Self, String> {
        Ok(Self::signing(wall, format!("/v1/walls/{wall}/{route}"), asked.hash(target).map_err(shown)?))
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
fn declared_kind<B: Body>(version: &Version<B>) -> Value {
    json!({"class": version.class().number(), "name": version.name(), "version": version.version(), "body": version.encoded()})
}

/// What a text fact declared by the scene admits.
fn limits() -> Value {
    json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": "any"})
}

/// A fact declaration of `attribute`, as a body declares it.
fn fact_declared(attribute: Uuid) -> Value {
    json!({"fact": {"attribute": attribute.to_string(), "required": false, "limits": limits()}})
}

/// The wall the reads are asked of.
pub(crate) struct Scene {
    pub(crate) server: Server,
    pub(crate) client: Client,
    /// A unit of the kind Note: started open with a sensitive fact, closed, then its fact stated again: three versions.
    pub(crate) note: Uuid,
    /// A second Note, started with the first one's act and never changed: one version.
    pub(crate) later: Uuid,
    /// The state attribute of a Note, and the sensitive fact it states.
    pub(crate) state: Uuid,
    pub(crate) fact: Uuid,
    /// The acts that made the note's three versions, in order.
    pub(crate) acts: [Uuid; 3],
    /// The acts by which the wall moved to Note version 1, Circle version 1, Note version 2 and the operation kind, in order.
    pub(crate) declared: [Uuid; 4],
    /// A unit of the kind Agent that begins the node and stays in it.
    pub(crate) first: Uuid,
    /// The other unit of the node: it joined and left.
    pub(crate) second: Uuid,
    /// The node of the kind Circle.
    pub(crate) node: Uuid,
}

impl Scene {
    /// A wall founded under a project, its kinds declared in the project and the wall moved to them, its units started and changed, and
    /// a node begun with one member, joined by another that then leaves.
    pub(crate) fn built() -> Result<Self, String> {
        let server = Server::start()?;
        let project = Client::found_project(&server)?;
        let (fact, state, node_state) = (id::issue(), id::issue(), id::issue());
        let note = |closing: bool| -> Result<Entity, String> {
            let kind = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(fact, Sensitivity::Sensitive)).and_then(|kind| kind.then("open", "closed")).map_err(shown)?;
            if !closing {
                return Ok(kind);
            }
            let forbidden = FactValue::text("forbidden").map_err(shown)?;
            let rule = Rule::declared(Operand::Fact { holder: Holder::Unit, attribute: fact, fact_type: FactType::Text }, Operator::NotEqual, Operand::Constant(RuleValue::fact(forbidden))).map_err(shown)?;
            kind.then("closed", "open").and_then(|kind| kind.ruled(rule)).map_err(shown)
        };
        let (shelf, note_one) = Shelf::<Entity>::of(project.wall).declared(NOTE, note(false)?).map_err(shown)?;
        let note_two = shelf.declared(NOTE, note(true)?).map_err(shown)?.1;
        // A body that declares a kind names, in its own declarations, every attribute the kind names, and carries one kind: so each kind
        // has its own state attribute and its own act. A second version of a kind names attributes the wall already holds, so it is the
        // old form's act, which the wall's standing declarations stand for.
        let circle = Membership::stating(node_state, Sensitivity::NotSensitive, Access::Open, &["open"], &["active"], Direction::Flat)
            .and_then(|stating: Stating| Count::between(1, 5).and_then(|per_node| stating.rule("open", "active", per_node, Count::at_most(3))))
            .and_then(Stating::declared)
            .map_err(shown)?;
        let circle = Shelf::<Membership>::of(project.wall).declared(CIRCLE, circle).map_err(shown)?.1;
        let quick = OperationKind::declared(&[("words", ParameterType::Fact(FactType::Text))], Operation::Start, vec![Bound::start("fresh", NOTE, &[(fact, "words")]).map_err(shown)?], &[]).map_err(shown)?;
        let quick = Shelf::<OperationKind>::of(project.wall).declared(QUICK, quick).map_err(shown)?.1;
        let kind_act = |reason: &str, declarations: Vec<Value>, kind: Value| with(with(body(reason), "declarations", Value::Array(declarations))?, "kinds_declared", json!([kind]));
        // The project declares the kinds (design.md 4.7: a developer's kinds are held once, in the project); a wall holds a kind in force
        // only by its own move to the version, carrying the act the project declared it by, as the project's wall sealed it.
        let _noted = project.act_body(&server, &kind_act("declares the note", vec![fact_declared(fact), fact_declared(state)], declared_kind(&note_one))?, Operation::Declare)?.applied("the project's declaration of the note kind")?;
        let _circled = project.act_body(&server, &kind_act("declares the circle", vec![fact_declared(node_state)], declared_kind(&circle))?, Operation::Declare)?.applied("the project's declaration of the circle kind")?;
        let _first = sealed::seal(&server, project.wall, Environment::Live)?;
        let (agent, noted, circled) = (project.declaring(&server, "Agent")?, project.declaring(&server, NOTE)?, project.declaring(&server, CIRCLE)?);
        let client = Client::found_under(&server, &common::Project::of(project.wall, agent), common::open)?.restated(&server)?;
        // The wall declares the attributes the kinds name, then moves to each kind.
        let attributes = with(body("declares the attributes the kinds name"), "declarations", json!([fact_declared(fact), fact_declared(state), fact_declared(node_state)]))?;
        let _attributes = client.act_body(&server, &attributes, Operation::Declare)?.applied("the wall's declaration of the attributes")?;
        let standing = [FactDeclaration::parse(&state.to_string(), &widest(FactType::Text)).map_err(shown)?, FactDeclaration::parse(&fact.to_string(), &widest(FactType::Text)).map_err(shown)?, FactDeclaration::parse(&node_state.to_string(), &widest(FactType::Text)).map_err(shown)?];
        let noted = client.moved(&server, "moves to the first version of the note", &Carried::moved(project.wall, &note_one, noted, &standing).map_err(shown)?)?;
        let circled = client.moved(&server, "moves to the circle", &Carried::moved(project.wall, &circle, circled, &standing).map_err(shown)?)?;
        let carried = Carried::declared(project.wall, &note_two, &standing).map_err(shown)?.facts().map_err(shown)?;
        let _renoted = project.act_command(&server, "declares the second version of the note", carried)?.applied("the project's second version of the note kind")?;
        let _quicked = project.act_body(&server, &kind_act("declares the quick note", Vec::new(), declared_kind(&quick))?, Operation::Declare)?.applied("the project's declaration of the operation kind")?;
        let _second = sealed::seal(&server, project.wall, Environment::Live)?;
        let (renoted, quicked) = (project.declaring(&server, NOTE)?, project.declaring(&server, QUICK)?);
        let renoted = client.moved(&server, "moves to the second version of the note", &Carried::moved(project.wall, &note_two, renoted, &standing).map_err(shown)?)?;
        let quicked = client.moved(&server, "moves to the quick note", &Carried::moved(project.wall, &quick, quicked, &standing).map_err(shown)?)?;
        let opened = |kind: &str, attribute: Uuid, words: &str| json!({"kind": kind, "version": 1, "facts": [{"attribute": attribute.to_string(), "value": text(words), "stance": "assert"}]});
        let noting = |words: &str| json!({"kind": NOTE, "version": 1, "facts": [
            {"attribute": state.to_string(), "value": text("open"), "stance": "assert"},
            {"attribute": fact.to_string(), "value": text(words), "stance": "assert"},
        ]});
        let started = with(body("starts two notes and two agents"), "starts", json!([noting("first words"), noting("later words"), opened("Agent", STATE, "active"), opened("Agent", STATE, "active")]))?;
        let made = client.act_body(&server, &started, Operation::Start)?;
        let began = made.applied("the starts of a body")?;
        let units = made.units()?;
        let (note, later, first, second) = match units.as_slice() {
            [note, later, first, second] => (*note, *later, *first, *second),
            other => return Err(format!("the start named {} units, want 4: {made:?}", other.len())),
        };
        let closes = with(body("closes the note"), "changes", json!([{"target": {"unit": note.to_string()}, "facts": [{"attribute": state.to_string(), "value": text("closed"), "stance": "assert"}]}]))?;
        let closed = client.act_body(&server, &closes, Operation::State)?.applied("the note closed")?;
        let words = with(body("states the note's words again"), "changes", json!([{"target": {"unit": note.to_string()}, "facts": [{"attribute": fact.to_string(), "value": text("second words"), "stance": "assert"}]}]))?;
        let stated = client.act_body(&server, &words, Operation::State)?.applied("the note's words")?;
        let begun = json!({"first": {"unit": first.to_string()}, "others": [], "facts": [{"attribute": node_state.to_string(), "value": text("open")}], "kind": {"name": CIRCLE, "version": 1}});
        let beginning = client.act_body(&server, &with(body("begins a circle"), "nodes_begun", json!([begun]))?, Operation::Join)?.applied("the node begun")?;
        let node = Beginning::by(client.wall, beginning, 0, &Named::unit(&first.to_string()).map_err(shown)?, Under::of(CIRCLE, 1).map_err(shown)?).map_err(shown)?.id();
        let link = || json!([{"member": {"unit": second.to_string()}, "node": node.to_string()}]);
        let _joined = client.act_body(&server, &with(body("a second member joins"), "joins", link())?, Operation::Join)?.applied("the join")?;
        let _left = client.act_body(&server, &with(body("the second member leaves"), "leaves", link())?, Operation::Leave)?.applied("the leave")?;
        Ok(Self { server, client, note, later, state, fact, acts: [began, closed, stated], declared: [noted, circled, renoted, quicked], first, second, node })
    }
}

impl Server {
    /// The front's binary as `start` starts it, with one difference: the sealer's key its head store is read under is the key of
    /// `support::project::sealer`, whose seed the test holds, so the test is the sealer and can sign the heads the routes read.
    pub(crate) fn start_sealed() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-reads-{}.key", id::issue()));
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

    /// The sandbox database's URL, which the test reads the wall's blocks from as the sealer does.
    pub(crate) fn sandbox_url(&self) -> &str {
        self.sandbox.url()
    }

    /// The wall keys' database's URL.
    pub(crate) fn keys_url(&self) -> &str {
        self.keys.url()
    }
}

/// A command posted to `wall`'s acts route in the old form, its bytes as the engine stores them.
fn post_command(server: &Server, wall: Uuid, command: &Command) -> Result<Reply, String> {
    let bytes = Command::encode(command).map_err(shown)?;
    server.send("POST", &format!("/v1/walls/{wall}/acts"), None, Some(&json!({"command": contract::wire::base64(&bytes)})))
}

impl Client {
    /// A wall founded with its first agent's `Read` grant narrowed to one attribute (`opened`) over the units it owns, and every
    /// other operation open: a list under it must show only the first agent's own units (the read grant's own reach). It is founded under
    /// the project `held`.
    pub(crate) fn found_narrow(server: &Server, held: &common::Project, opened: Uuid) -> Result<Self, String> {
        Self::found_under(server, held, |founding, operation| {
            if operation == Operation::Read { founding.granting_within(Operation::Read, Clauses::open().within(Clause::Fields([opened].into()))) } else { founding.granting(operation) }
        })
    }
}

/// A second agent of a wall: its unit and a key of its own, so a test can sign acts and reads as it. It holds the grants the
/// narrow scene gives it and no read grant, so a read it signs is refused JG1032.
pub(crate) struct Other {
    pub(crate) wall: Uuid,
    pub(crate) origin: Uuid,
    pub(crate) agent: Uuid,
    pub(crate) action: Uuid,
    pub(crate) key: Uuid,
    pub(crate) secret: Vec<u8>,
}

impl Other {
    fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    pub(crate) fn public(&self) -> Result<PublicKey, String> {
        Ok(self.origin_key()?.public())
    }

    fn signer(&self) -> Result<Signer, String> {
        let custom = format!("key-{}", id::issue());
        let named = |name: ClaimNamed| match name { ClaimNamed::Wall => self.wall, ClaimNamed::Id => id::issue(), ClaimNamed::Agent => self.agent, ClaimNamed::Action => self.action };
        Signer::new(self.origin_key()?, named, Custom::Key(custom)).map_err(shown)
    }

    fn proof_of(&self, hash: [u8; 32]) -> Result<Value, String> {
        let key = self.origin_key()?;
        let made = id::issue();
        let named = |name: ClaimNamed| match name { ClaimNamed::Wall => self.wall, ClaimNamed::Id => made, ClaimNamed::Agent => self.agent, ClaimNamed::Action => self.action };
        let received = Claim::new(&key, named, hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(ProofBody::shown(&received))
    }

    /// The read `ask` signed by this agent's key: its own claim over the ask's wall and hash.
    pub(crate) fn get(&self, server: &Server, ask: &Ask) -> Result<Reply, String> {
        let proof = self.proof_of(ask.hash)?;
        server.send("GET", &ask.path, Some(&proof), None)
    }
}

/// A wall whose first agent holds one narrow read grant (one attribute, over the units it owns) and every other operation openly.
/// A second agent with a key of its own holds `Start` and starts a note and an agent of its own; a node holds one member of each,
/// so a list by kind and a list by node must show only the first agent's own units and a read by the second agent is refused for a
/// grant it does not hold.
pub(crate) struct Narrow {
    pub(crate) server: Server,
    pub(crate) client: Client,
    pub(crate) other: Other,
    pub(crate) note: [Uuid; 2],
    pub(crate) theirs: Uuid,
    pub(crate) first: Uuid,
    pub(crate) second: Uuid,
    pub(crate) node: Uuid,
    pub(crate) starts_act: Uuid,
    pub(crate) other_act: Uuid,
}

impl Narrow {
    /// The wall and its scene, made through the developer's signed body: the kinds Note and Circle, two notes and an agent of the
    /// first agent's, the second agent and its key, the second agent's own note and agent, and a node holding one member of each.
    pub(crate) fn built() -> Result<Self, String> {
        let server = Server::start()?;
        let opened = id::issue();
        let project = Client::found_project(&server)?;
        let (state, node_state) = (id::issue(), id::issue());
        let note = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(opened, Sensitivity::NotSensitive)).map_err(shown)?;
        let (_shelf, note_one) = Shelf::<Entity>::of(project.wall).declared(NOTE, note).map_err(shown)?;
        let circle = Membership::stating(node_state, Sensitivity::NotSensitive, Access::Open, &["open"], &["active"], Direction::Flat)
            .and_then(|stating: Stating| Count::between(1, 5).and_then(|per_node| stating.rule("open", "active", per_node, Count::at_most(3))))
            .and_then(Stating::declared)
            .map_err(shown)?;
        let circle = Shelf::<Membership>::of(project.wall).declared(CIRCLE, circle).map_err(shown)?.1;
        let kind_act = |reason: &str, declarations: Vec<Value>, kind: Value| with(with(body(reason), "declarations", Value::Array(declarations))?, "kinds_declared", json!([kind]));
        // The project declares the kinds; the wall, founded under it, declares the attributes and moves to each kind (as `Scene::built`).
        let _noted = project.act_body(&server, &kind_act("declares the narrow note", vec![fact_declared(opened), fact_declared(state)], declared_kind(&note_one))?, Operation::Declare)?.applied("the project's declaration of the narrow note kind")?;
        let _circled = project.act_body(&server, &kind_act("declares the narrow circle", vec![fact_declared(node_state)], declared_kind(&circle))?, Operation::Declare)?.applied("the project's declaration of the narrow circle kind")?;
        let _sealed = sealed::seal(&server, project.wall, Environment::Live)?;
        let (agent, noted, circled) = (project.declaring(&server, "Agent")?, project.declaring(&server, NOTE)?, project.declaring(&server, CIRCLE)?);
        let client = Client::found_narrow(&server, &common::Project::of(project.wall, agent), opened)?;
        let attributes = with(body("declares the attributes the narrow kinds name"), "declarations", json!([fact_declared(opened), fact_declared(state), fact_declared(node_state)]))?;
        let _attributes = client.act_body(&server, &attributes, Operation::Declare)?.applied("the wall's declaration of the narrow attributes")?;
        let standing = [FactDeclaration::parse(&state.to_string(), &widest(FactType::Text)).map_err(shown)?, FactDeclaration::parse(&opened.to_string(), &widest(FactType::Text)).map_err(shown)?, FactDeclaration::parse(&node_state.to_string(), &widest(FactType::Text)).map_err(shown)?];
        let _noted = client.moved(&server, "moves to the narrow note", &Carried::moved(project.wall, &note_one, noted, &standing).map_err(shown)?)?;
        let _circled = client.moved(&server, "moves to the narrow circle", &Carried::moved(project.wall, &circle, circled, &standing).map_err(shown)?)?;
        let noting = |words: &str| json!({"kind": NOTE, "version": 1, "facts": [
            {"attribute": state.to_string(), "value": text("open"), "stance": "assert"},
            {"attribute": opened.to_string(), "value": text(words), "stance": "assert"},
        ]});
        let opened_agent = |words: &str| json!({"kind": "Agent", "version": 1, "facts": [{"attribute": STATE.to_string(), "value": text(words), "stance": "assert"}]});
        let started = with(body("starts two notes and an agent of the first agent's"), "starts", json!([noting("first words"), noting("later words"), opened_agent("active")]))?;
        let made = client.act_body(&server, &started, Operation::Start)?;
        let starts_act = made.applied("the first agent's starts in the narrow scene")?;
        let units = made.units()?;
        let (first_note, second_note, first) = match units.as_slice() {
            [one, other, agent] => (*one, *other, *agent),
            more => return Err(format!("the narrow scene started {} units, want 3: {made:?}", more.len())),
        };
        let m_start = Starting::of_version(&agent_kind(client.project)?).map_err(shown)?.stating(FactAsk::new(STATE, FactValue::text("active").map_err(shown)?, Stance::Assert));
        let other = Other { wall: client.wall, origin: id::issue(), agent: m_start.unit(), action: id::issue(), key: id::issue(), secret: secret() };
        let started_m = Command::new(client.signer()?, String::from("starts the other agent"), Vec::new()).map_err(shown)?.starting(m_start.clone());
        let _m = post_command(&server, client.wall, &started_m)?.applied("the other agent started")?;
        let keyed = Command::new(client.signer()?, String::from("begins the other agent's key"), Vec::new()).map_err(shown)?.beginning_key(other.public()?);
        let _key = post_command(&server, client.wall, &keyed)?.applied("the other agent's key begun")?;
        let granting = Command::new(client.signer()?, String::from("grants the other agent Start"), Vec::new()).map_err(shown)?.creating_grant(&NewGrant::new(Operation::Start, &m_start)).map_err(shown)?;
        let _grant = post_command(&server, client.wall, &granting)?.applied("the other agent granted Start")?;
        let theirs = Starting::of_version(&note_one).map_err(shown)?
            .stating(FactAsk::new(state, FactValue::text("open").map_err(shown)?, Stance::Assert))
            .stating(FactAsk::new(opened, FactValue::text("their words").map_err(shown)?, Stance::Assert));
        let theirs_id = theirs.unit();
        let second = Starting::of_version(&agent_kind(client.project)?).map_err(shown)?.stating(FactAsk::new(STATE, FactValue::text("active").map_err(shown)?, Stance::Assert));
        let second_id = second.unit();
        let their_starts = Command::new(other.signer()?, String::from("the other agent starts its own note and agent"), Vec::new()).map_err(shown)?.starting(theirs).starting(second);
        let other_act = post_command(&server, client.wall, &their_starts)?.applied("the other agent's starts")?;
        let beginning = client.act_body(&server, &with(body("begins a circle"), "nodes_begun", json!([{
            "first": {"unit": first.to_string()},
            "others": [{"unit": second_id.to_string()}],
            "facts": [{"attribute": node_state.to_string(), "value": text("open")}],
            "kind": {"name": CIRCLE, "version": 1},
        }]))?, Operation::Join)?.applied("the narrow circle begun")?;
        let node = Beginning::by(client.wall, beginning, 0, &Named::unit(&first.to_string()).map_err(shown)?, Under::of(CIRCLE, 1).map_err(shown)?).map_err(shown)?.id();
        Ok(Self { server, client, other, note: [first_note, second_note], theirs: theirs_id, first, second: second_id, node, starts_act, other_act })
    }
}
