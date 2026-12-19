//! The front over real HTTP (ADR 0005 section 8): the binary is started by each test on two databases of its own on the Postgres
//! `DATABASE_URL` names (sandbox, and live), and a client that holds its own keys founds walls, acts and reads through the routes
//! only. Every command is built by the engine's own types on the client's side and sent as its stored bytes; every refusal is asserted
//! by its exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use engine::command::{Command, Declare, DeclaringCommand, FactAsk, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use record::fact::Stance;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::{Arc, Barrier};
use support::database::Database;
use test_units::wall::{STATE, active, shown, widest};
use trigger::claim::{Claim, Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::Version;

/// The front's binary, started on two fresh databases; it is killed, then its databases dropped, when the test ends.
struct Server {
    child: Child,
    address: String,
    portal: Vec<u8>,
    sealer_key: std::path::PathBuf,
    _sandbox: Database,
    _live: Database,
    _keys: Database,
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
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    fn text(&self, field: &str) -> Result<String, String> {
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no text {field} in {self:?}"))
    }

    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(format!("{what}: want {status} {code}, got {self:?}"))
        }
    }

    /// The reply must be an applied act; its transaction is returned.
    fn applied(&self, what: &str) -> Result<Uuid, String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            id::parse(&self.text("transaction")?).map_err(shown)
        } else {
            Err(format!("{what}: want applied, got {self:?}"))
        }
    }
}

impl Server {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-{}.key", id::issue()));
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(support::head_store(&sealer_key)?)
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
        Ok(Self { child, address, portal, sealer_key, _sandbox: sandbox, _live: live, _keys: keys })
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
}

/// The Agent kind a wall founded as its own project declares: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body).map_err(shown)?.1)
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// A key of the client: its id and its secret, of the client's origin and agent.
#[derive(Clone)]
struct Held {
    id: Uuid,
    secret: Vec<u8>,
}

/// A developer's side of a wall: its id, the origin and agent its keys belong to and the key it signs with.
struct Client {
    wall: Uuid,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: Held,
}

impl Client {
    fn origin_key(&self, held: &Held) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => held.id, KeyNamed::Agent => self.agent }, &held.secret).map_err(shown)
    }

    /// A signer of the wall `wall` with `held`, its claim id `made`, and a custom key of its own.
    fn signer_at(&self, held: &Held, wall: Uuid, made: Uuid) -> Result<Signer, String> {
        let custom = format!("key-{}", id::issue());
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(self.origin_key(held)?, named, trigger::claim::Custom::Key(custom.clone())).map_err(shown)
    }

    fn signer(&self) -> Result<Signer, String> {
        self.signer_at(&self.key, self.wall, id::issue())
    }

    /// The wall issued by the front in `environment` and founded by this client's first key, as its own project: its founding act starts
    /// the first agent under the Agent kind it declares, grants it every operation and declares the state attribute. The first key's
    /// name must show the environment (ADR 0005 section 4).
    fn found(server: &Server, environment: &str) -> Result<Self, String> {
        let (client, mut body) = Self::issued(server, environment)?;
        if let Some(fields) = body.as_object_mut() {
            let _wall = fields.remove("wall");
        }
        let founded = Portal::of(server)?.send(server, "POST", &format!("/v1/walls/{}/founding", client.wall), Some(&body))?;
        let _transaction = founded.applied("the founding act")?;
        let name = founded.text("key")?;
        let prefix = if environment == "live" { "sreg_key_prod_" } else { "sreg_key_test_" };
        match name.strip_prefix(prefix) {
            Some(rest) if rest.len() == 24 && rest.chars().all(|letter| letter.is_ascii_digit() || letter.is_ascii_lowercase()) => Ok(client),
            Some(_rest) => Err(format!("the first key's name {name:?} is not {prefix} and 24 base32 letters")),
            None => Err(format!("the first key's name {name:?} does not start with {prefix}")),
        }
    }

    /// A wall issued by the front in `environment`, with the founding body its developer signs for it, not yet sent: its wall, its
    /// founding act and its first key.
    fn issued(server: &Server, environment: &str) -> Result<(Self, Value), String> {
        let issued = Portal::of(server)?.send(server, "POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        let wall = id::parse(&issued.text("wall")?).map_err(shown)?;
        let first = Starting::of_version(&agent_kind(wall)?).map_err(shown)?;
        let client = Self { wall, origin: id::issue(), agent: first.unit(), action: id::issue(), key: Held { id: id::issue(), secret: secret() } };
        let public = client.origin_key(&client.key)?.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
        let carried = Carried::declared(wall, &agent_kind(wall)?, [&state]).map_err(shown)?;
        let mut founding = Founding::new(client.signer()?, String::from("founds the wall"), first, &carried).map_err(shown)?.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding).map_err(shown)?;
        let body = json!({
            "wall": wall.to_string(),
            "command": contract::wire::base64(&engine::command::Command::encode(&command).map_err(shown)?),
            "key": {"origin": client.origin.to_string(), "id": client.key.id.to_string(), "agent": client.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        Ok((client, body))
    }

    fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)
    }

    /// The command posted to `wall`'s acts route.
    fn post(server: &Server, wall: Uuid, command: &Command) -> Result<Reply, String> {
        let bytes = engine::command::Command::encode(command).map_err(shown)?;
        server.send("POST", &format!("/v1/walls/{wall}/acts"), None, Some(&json!({"command": contract::wire::base64(&bytes)})))
    }

    fn act(&self, server: &Server, command: &Command) -> Result<Reply, String> {
        Self::post(server, self.wall, command)
    }

    /// A start of an agent unit stating its state, as a command of its own.
    fn agent_start(&self, reason: &str) -> Result<(Uuid, Command), String> {
        let starting = Starting::of_version(&agent_kind(self.wall)?).map_err(shown)?.stating(active()?);
        let unit = starting.unit();
        Ok((unit, self.command(reason)?.starting(starting)))
    }

    /// An agent unit started, applied: the unit and its transaction.
    fn start_agent(&self, server: &Server) -> Result<(Uuid, Uuid), String> {
        let (unit, command) = self.agent_start("starts an agent")?;
        Ok((unit, self.act(server, &command)?.applied("the start of an agent")?))
    }

    /// The proof of a read of `asked` about `target` on `wall`, signed by `held`.
    fn proof_on(&self, held: &Held, wall: Uuid, asked: contract::wire::Asked, target: Uuid) -> Result<Value, String> {
        let key = self.origin_key(held)?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        let hash = asked.hash(target).map_err(shown)?;
        let received = Claim::new(&key, named, hash, trigger::claim::Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(contract::wire::ProofBody::shown(&received))
    }

    fn read_on(&self, server: &Server, wall: Uuid, held: &Held, unit: Uuid) -> Result<Reply, String> {
        let proof = self.proof_on(held, wall, contract::wire::Asked::Facts, unit)?;
        server.send("POST", &format!("/v1/walls/{wall}/reads"), None, Some(&json!({"unit": unit.to_string(), "proof": proof})))
    }

    fn read(&self, server: &Server, unit: Uuid) -> Result<Reply, String> {
        self.read_on(server, self.wall, &self.key, unit)
    }

    fn outcome(&self, server: &Server, transaction: Uuid) -> Result<Reply, String> {
        let proof = self.proof_on(&self.key, self.wall, contract::wire::Asked::Outcome, transaction)?;
        server.send("GET", &format!("/v1/walls/{}/outcomes/{transaction}", self.wall), Some(&proof), None)
    }

    /// The wall declares a text fact; the attribute is returned.
    fn declare_note(&self, server: &Server) -> Result<Uuid, String> {
        let note = base::id::issue();
        let declaring = DeclaringCommand::new(self.signer()?, String::from("declares a note"))
            .map_err(shown)?
            .declaring(Declare::Fact(FactDeclaration::parse(&note.to_string(), &widest(FactType::Text)).map_err(shown)?));
        let _declared = self.act(server, &Command::from(declaring))?.applied("the declaration of a fact")?;
        Ok(note)
    }
}

/// The facts a read gave, as (attribute, base64 value) pairs.
fn facts_of(reply: &Reply) -> Result<Vec<(String, String)>, String> {
    if reply.status != 200 {
        return Err(format!("the read: want 200, got {reply:?}"));
    }
    let facts = reply.body.get("facts").and_then(Value::as_array).ok_or_else(|| format!("no facts in {reply:?}"))?;
    facts
        .iter()
        .map(|fact| {
            let field = |name: &str| fact.get(name).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no {name} in {fact:?}"));
            Ok((field("attribute")?, field("value")?))
        })
        .collect()
}

/// The path of ADR 0005 section 8 the front carries: a sandbox wall founded over HTTP with the developer's own key, a fact declared,
/// a unit started stating its state, its fact read back, and its outcome read back naming its transaction and agent.
#[test]
fn correct_a_wall_founded_over_http_declares_starts_a_unit_and_reads_its_fact_and_outcome_back() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let _note = client.declare_note(&server)?;
    let (unit, transaction) = client.start_agent(&server)?;
    let facts = facts_of(&client.read(&server, unit)?)?;
    let state = base::fact::FactValue::text(base::text::parse("active").map_err(shown)?).map_err(shown)?;
    let want = vec![(STATE.to_string(), contract::wire::base64(&state.encode()))];
    if facts != want {
        return Err(format!("the unit's facts: want {want:?}, got {facts:?}"));
    }
    let outcome = client.outcome(&server, transaction)?;
    if outcome.status == 200 && outcome.text("outcome")? == "applied" && outcome.text("transaction")? == transaction.to_string() && outcome.text("agent")? == client.agent.to_string() {
        Ok(())
    } else {
        Err(format!("the outcome: want applied of {transaction} by {}, got {outcome:?}", client.agent))
    }
}

/// Bar 12: the contract is versioned and names every route.
#[test]
fn compatible_the_contract_is_versioned_and_names_every_route() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).map(Vec::len);
    if contract.status == 200 && contract.body.get("version").and_then(Value::as_i64) == Some(contract::CONTRACT_VERSION) && routes == Some(57) {
        Ok(())
    } else {
        Err(format!("the contract: want version {} and 57 routes, got {contract:?}", contract::CONTRACT_VERSION))
    }
}

/// Bar 6: a command signed by another secret under the wall's key id is unproven with ProofDoesNotMatch (JG411), beside a start
/// signed by the wall's key, applied.
#[test]
fn enforced_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let _own = client.start_agent(&server)?;
    let forged = Held { id: client.key.id, secret: secret() };
    let starting = Starting::of_version(&agent_kind(client.wall)?).map_err(shown)?.stating(active()?);
    let command = Command::new(client.signer_at(&forged, client.wall, id::issue())?, String::from("a forged start"), Vec::new()).map_err(shown)?.starting(starting);
    client.act(&server, &command)?.refused(403, "JG411", "a command signed by another secret")
}

/// Bar 6 and the wall-match guard: a claim for wall B posted to wall A is refused by the front with ClaimOfAnotherWall (JG416)
/// before wall A's writer sees it; the same command posted to wall B is applied.
#[test]
fn enforced_a_claim_for_another_wall_is_refused_jg416_by_the_front() -> Result<(), String> {
    let server = Server::start()?;
    let first = Client::found(&server, "sandbox")?;
    let second = Client::found(&server, "sandbox")?;
    let (_unit, command) = second.agent_start("a start of wall B")?;
    Client::post(&server, first.wall, &command)?.refused(403, "JG416", "a claim for wall B posted to wall A")?;
    let _applied = second.act(&server, &command)?.applied("the same claim posted to wall B")?;
    Ok(())
}

/// Bar 6: a retired key is refused with KeyEnded (JG409): a second key is begun by the first (BeginKey), the first is ended by the
/// second (EndKey), the second's next act is applied and the first's is unproven.
#[test]
fn enforced_a_retired_key_is_refused_jg409_and_its_successor_is_applied() -> Result<(), String> {
    let server = Server::start()?;
    let mut client = Client::found(&server, "sandbox")?;
    let old = client.key.clone();
    let new = Held { id: id::issue(), secret: secret() };
    let begin = client.command("begins a second key")?.beginning_key(client.origin_key(&new)?.public());
    let _begun = client.act(&server, &begin)?.applied("BeginKey")?;
    client.key = new;
    let end = client.command("ends the first key")?.ending_key(old.id);
    let _ended = client.act(&server, &end)?.applied("EndKey")?;
    let _successor = client.start_agent(&server)?;
    client.key = old;
    let (_unit, command) = client.agent_start("an act of a retired key")?;
    client.act(&server, &command)?.refused(403, "JG409", "an act signed by a retired key")
}

/// Bar 4: an act on a wall the front does not hold is refused with WallUnknown (JG1505, 404); bodies of another shape are malformed
/// (400) and an unknown route is 404; the same command on its own wall is applied.
#[test]
fn connected_an_act_on_an_unknown_wall_is_refused_jg1505_and_malformed_bodies_are_400() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let (_unit, command) = client.agent_start("a start")?;
    Client::post(&server, id::issue(), &command)?.refused(404, "JG1505", "an act on an unknown wall")?;
    let acts = format!("/v1/walls/{}/acts", client.wall);
    server.send("POST", &acts, None, Some(&json!({"command": "not base64!"})))?.refused(400, "JG1503", "a command that is not base64")?;
    server.send("POST", &acts, None, Some(&json!({"order": "x"})))?.refused(400, "JG1502", "a body of another shape")?;
    server.send("POST", "/v1/nowhere", None, None)?.refused(404, "JG1504", "a route nobody serves")?;
    let _applied = client.act(&server, &command)?.applied("the same command on its own wall")?;
    Ok(())
}

/// ADR 0005 section 5: a claim made more than 60 seconds before the front's time is refused (JG1507).
#[test]
fn enforced_a_claim_older_than_sixty_seconds_is_refused_jg1507() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?.as_secs();
    let old = uuid::Uuid::new_v7(uuid::Timestamp::from_unix(uuid::NoContext, now.saturating_sub(120), 0));
    let starting = Starting::of_version(&agent_kind(client.wall)?).map_err(shown)?.stating(active()?);
    let command = Command::new(client.signer_at(&client.key, client.wall, old)?, String::from("an old claim"), Vec::new()).map_err(shown)?.starting(starting);
    client.act(&server, &command)?.refused(403, "JG1507", "a claim made two minutes ago")
}

/// Bar 7 and bar 10: a start stating a fact the Agent kind does not describe is refused and recorded (409), the unit it would have
/// started holds no fact, and its outcome reads back refused with its code and its agent.
#[test]
fn atomic_a_refused_start_leaves_no_fact_and_its_outcome_names_its_code_and_agent() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let note = client.declare_note(&server)?;
    let value = base::fact::FactValue::text(base::text::parse("a note").map_err(shown)?).map_err(shown)?;
    let starting = Starting::of_version(&agent_kind(client.wall)?).map_err(shown)?.stating(active()?).stating(FactAsk::new(note, value, Stance::Assert));
    let unit = starting.unit();
    let refused = client.act(&server, &client.command("an agent stating a note")?.starting(starting))?;
    refused.refused(409, "JG1205", "an agent stating a fact its kind does not describe")?;
    let transaction = id::parse(&refused.text("transaction")?).map_err(shown)?;
    let facts = facts_of(&client.read(&server, unit)?)?;
    if !facts.is_empty() {
        return Err(format!("a refused start left facts: {facts:?}"));
    }
    let outcome = client.outcome(&server, transaction)?;
    if outcome.text("outcome")? == "refused" && outcome.text("code")? == "JG1205" && outcome.text("agent")? == client.agent.to_string() {
        Ok(())
    } else {
        Err(format!("the refused outcome: want refused JG1205 by {}, got {outcome:?}", client.agent))
    }
}

/// Bar 6, the key check of reads: a read signed by another secret under the wall's key id is refused (JG411), beside the same read
/// signed by the wall's key, answered.
#[test]
fn enforced_a_read_with_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let (unit, _transaction) = client.start_agent(&server)?;
    let _facts = facts_of(&client.read(&server, unit)?)?;
    let forged = Held { id: client.key.id, secret: secret() };
    client.read_on(&server, client.wall, &forged, unit)?.refused(403, "JG411", "a read signed by another secret")
}

/// Bar 8: a sandbox key reads nothing of a live wall (KeyUnknown, JG405), and two developers' sandboxes are apart: one's key reads
/// nothing of the other's.
#[test]
fn isolated_a_sandbox_key_reads_nothing_of_a_live_wall_or_another_sandbox_jg405() -> Result<(), String> {
    let server = Server::start()?;
    let live = Client::found(&server, "live")?;
    let sandbox = Client::found(&server, "sandbox")?;
    let other = Client::found(&server, "sandbox")?;
    let (unit, _transaction) = live.start_agent(&server)?;
    let _facts = facts_of(&live.read(&server, unit)?)?;
    sandbox.read_on(&server, live.wall, &sandbox.key, unit)?.refused(403, "JG405", "a sandbox key reading the live wall")?;
    let (theirs, _transaction) = other.start_agent(&server)?;
    sandbox.read_on(&server, other.wall, &sandbox.key, theirs)?.refused(403, "JG405", "a sandbox key reading another developer's sandbox")
}

/// Bar 5, the request limit at its edge by environment (ADR 0005 section 6): reads in a burst of three times the limit are answered
/// up to the limit, the key's start act counted, and then refused with RequestsOverLimit (JG1508, 429). Two seconds hold at most twice the limit, so a burst of
/// three times it meets the edge whichever second it starts in.
fn limit_at_its_edge(environment: &str, limit: usize) -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, environment)?;
    let (unit, _transaction) = client.start_agent(&server)?;
    let proof = client.proof_on(&client.key, client.wall, contract::wire::Asked::Facts, unit)?;
    let body = json!({"unit": unit.to_string(), "proof": proof});
    let path = format!("/v1/walls/{}/reads", client.wall);
    // The burst is sent at once, every sender held at one barrier, so its rate is over the limit whatever one request costs on
    // the machine that runs it; requests sent one after another stay under 100 a second once a request takes 10 ms.
    let burst = limit.saturating_mul(3);
    let barrier = Barrier::new(burst);
    let sent: Vec<Result<Reply, String>> = std::thread::scope(|scope| {
        let senders: Vec<_> = (0..burst)
            .map(|_each| {
                scope.spawn(|| {
                    let _released = barrier.wait();
                    server.send("POST", &path, None, Some(&body))
                })
            })
            .collect();
        senders.into_iter().map(|sender| sender.join().map_err(|_lost| format!("{environment}: a sender of the burst was lost")).and_then(|reply| reply)).collect()
    });
    let replies = sent.into_iter().collect::<Result<Vec<Reply>, String>>()?;
    let answered = replies.iter().filter(|reply| reply.status == 200).count();
    let refused = replies.iter().find(|reply| reply.status != 200).ok_or_else(|| format!("{environment}: no request over the limit was refused"))?;
    refused.refused(429, "JG1508", "a request over the limit")?;
    let over = replies.iter().filter(|reply| reply.status == 429).count();
    // The start of the unit was a request of the same key: in the burst's first second it took one of the limit.
    let least = limit.saturating_sub(1);
    if answered >= least && answered <= limit.saturating_mul(2) && over.saturating_add(answered) == replies.len() {
        Ok(())
    } else {
        Err(format!("{environment}: want {least} to {} answered and the rest 429, got {answered} answered and {over} refused", limit.saturating_mul(2)))
    }
}

#[test]
fn correct_a_sandbox_key_makes_25_requests_a_second_and_the_next_is_refused_jg1508() -> Result<(), String> {
    limit_at_its_edge("sandbox", 25)
}

#[test]
fn correct_a_live_key_makes_100_requests_a_second_and_the_next_is_refused_jg1508() -> Result<(), String> {
    limit_at_its_edge("live", 100)
}

/// Bar 9: 20 callers behind a barrier post the same signed command to one wall: one transaction answers every one of them.
#[test]
fn concurrent_twenty_callers_of_one_command_get_one_transaction() -> Result<(), String> {
    let server = Arc::new(Server::start()?);
    let client = Client::found(&server, "sandbox")?;
    let (_unit, command) = client.agent_start("a start asked twenty times")?;
    let barrier = Arc::new(Barrier::new(20));
    let callers: Vec<_> = (0..20)
        .map(|_caller| {
            let (server, barrier, command, wall) = (Arc::clone(&server), Arc::clone(&barrier), command.clone(), client.wall);
            std::thread::spawn(move || {
                let _released = barrier.wait();
                Client::post(&server, wall, &command)
            })
        })
        .collect();
    let mut transactions = Vec::new();
    for caller in callers {
        let reply = caller.join().map_err(|_panicked| String::from("a caller panicked"))??;
        transactions.push(reply.applied("one of twenty callers")?);
    }
    transactions.dedup();
    if transactions.len() == 1 { Ok(()) } else { Err(format!("want one transaction, got {transactions:?}")) }
}

/// The portal's side of the platform wall: the ids the front shows and the portal's own secret.
struct Portal {
    wall: Uuid,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: Uuid,
    secret: Vec<u8>,
}

impl Portal {
    fn of(server: &Server) -> Result<Self, String> {
        let shown = server.send("GET", "/v1/platform", None, None)?;
        let field = |name: &str| id::parse(&shown.text(name)?).map_err(shown_failure);
        Ok(Self { wall: field("wall")?, origin: field("origin")?, agent: field("agent")?, action: field("action")?, key: field("key")?, secret: server.portal.clone() })
    }

    /// The portal's proof over `hash`, signed by `secret` under the portal's key id.
    fn proof_by(&self, secret: &[u8], hash: [u8; 32]) -> Result<Value, String> {
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, secret).map_err(shown)?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Ok(contract::wire::ProofBody::shown(&Claim::new(&key, named, hash, trigger::claim::Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?))
    }

    /// A platform request signed by the portal.
    fn send(&self, server: &Server, method: &str, target: &str, body: Option<&Value>) -> Result<Reply, String> {
        self.send_by(server, &self.secret, method, target, body)
    }

    fn send_by(&self, server: &Server, secret: &[u8], method: &str, target: &str, body: Option<&Value>) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, secret)?.proof(method, target, body)?;
        server.send(method, target, Some(&proof), body)
    }

    /// A developer started with their organization: the developer and the organization.
    fn start(&self, server: &Server, account: &str) -> Result<(Uuid, Uuid), String> {
        let started = self.send(server, "POST", "/v1/platform/developer", Some(&json!({"account": account, "organization": format!("{account}'s organization")})))?;
        if started.status != 200 {
            return Err(format!("the start of {account}: want 200, got {started:?}"));
        }
        Ok((id::parse(&started.text("developer")?).map_err(shown)?, id::parse(&started.text("organization")?).map_err(shown)?))
    }
}

fn shown_failure<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// The path of ADR 0005 section 8 from the start: a developer started by the portal with their organization, a product made with
/// its project and live walls and the developer's sandbox, each founded by the developer's own key, a unit started in the sandbox,
/// the product listed for the organization, and a second developer joining the product with a sandbox of their own.
#[test]
fn correct_a_started_developer_makes_a_product_acts_in_its_sandbox_and_a_second_developer_joins() -> Result<(), String> {
    let server = Server::start()?;
    let portal = Portal::of(&server)?;
    let (developer, organization) = portal.start(&server, "first")?;
    let (project, project_body) = Client::issued(&server, "live")?;
    let (live, live_body) = Client::issued(&server, "live")?;
    let (sandbox, sandbox_body) = Client::issued(&server, "sandbox")?;
    let asked = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "ledger", "project": project_body, "live": live_body, "sandbox": sandbox_body});
    let made = portal.send(&server, "POST", "/v1/platform/products", Some(&asked))?;
    if made.status != 200 || made.text("sandbox_wall")? != sandbox.wall.to_string() || made.text("live_wall")? != live.wall.to_string() {
        return Err(format!("the product: want 200 naming its walls, got {made:?}"));
    }
    let product = id::parse(&made.text("product")?).map_err(shown)?;
    let (unit, _transaction) = sandbox.start_agent(&server)?;
    let _facts = facts_of(&sandbox.read(&server, unit)?)?;
    let _live_unit = live.start_agent(&server)?;
    let listed = portal.send(&server, "GET", &format!("/v1/platform/products?organization={organization}"), None)?;
    let walls = base::fact::FactValue::bytes(project.wall.as_bytes()).map_err(shown)?;
    let products = listed.body.get("products").and_then(Value::as_array).ok_or_else(|| format!("no products in {listed:?}"))?;
    let named = products.iter().any(|each| each.get("product").and_then(Value::as_str) == Some(product.to_string().as_str()) && each.get("project_wall").and_then(|wall| wall.get("stated")).and_then(Value::as_str) == Some(contract::wire::base64(&walls.encode()).as_str()));
    if products.len() != 1 || !named {
        return Err(format!("the organization's products: want the one product and its project wall, got {listed:?}"));
    }
    let (second, _theirs) = portal.start(&server, "second")?;
    let (joined, joined_body) = Client::issued(&server, "sandbox")?;
    let member = portal.send(&server, "POST", &format!("/v1/platform/products/{product}/members"), Some(&json!({"developer": second.to_string(), "sandbox": joined_body})))?;
    if member.status != 200 || member.text("sandbox_wall")? != joined.wall.to_string() {
        return Err(format!("the member: want 200 naming their sandbox, got {member:?}"));
    }
    let _theirs = joined.start_agent(&server)?;
    Ok(())
}

/// ADR 0005 section 2: a platform act for a developer the platform never started is refused with DeveloperNotStarted (JG1514);
/// a platform request the portal's key did not sign is unproven (JG411); a product of an unknown id has no members (JG1516).
#[test]
fn enforced_a_platform_act_before_the_start_is_refused_jg1514_and_an_unsigned_request_jg411() -> Result<(), String> {
    let server = Server::start()?;
    let portal = Portal::of(&server)?;
    let (developer, organization) = portal.start(&server, "first")?;
    let (_project, project_body) = Client::issued(&server, "live")?;
    let (_live, live_body) = Client::issued(&server, "live")?;
    let (_sandbox, sandbox_body) = Client::issued(&server, "sandbox")?;
    let stranger = json!({"developer": id::issue().to_string(), "organization": organization.to_string(), "name": "ledger", "project": project_body.clone(), "live": live_body.clone(), "sandbox": sandbox_body.clone()});
    portal.send(&server, "POST", "/v1/platform/products", Some(&stranger))?.refused(403, "JG1514", "a product of a developer never started")?;
    let forged = portal.send_by(&server, &secret(), "POST", "/v1/platform/developer", Some(&json!({"account": "forged", "organization": "forged"})))?;
    forged.refused(403, "JG411", "a start the portal's key did not sign")?;
    let (_joined, joined_body) = Client::issued(&server, "sandbox")?;
    let unknown = format!("/v1/platform/products/{}/members", id::issue());
    portal.send(&server, "POST", &unknown, Some(&json!({"developer": developer.to_string(), "sandbox": joined_body})))?.refused(404, "JG1516", "a member of a product never made")?;
    let own = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "ledger", "project": project_body, "live": live_body, "sandbox": sandbox_body});
    let made = portal.send(&server, "POST", "/v1/platform/products", Some(&own))?;
    if made.status == 200 { Ok(()) } else { Err(format!("the same product of the started developer: want 200, got {made:?}")) }
}

/// ADR 0005 section 2 (founder, 2026-11-27): a second factor is not required. A live key's beginning is applied with no second factor,
/// with a factor ten minutes old and with a fresh one. A sandbox key's beginning needs none.
#[test]
fn enforced_a_live_key_is_applied_with_no_second_factor_or_an_old_one() -> Result<(), String> {
    let server = Server::start()?;
    let portal = Portal::of(&server)?;
    let live = Client::found(&server, "live")?;
    let begin = |client: &Client| -> Result<Command, String> {
        let next = Held { id: id::issue(), secret: secret() };
        Ok(client.command("begins a key")?.beginning_key(client.origin_key(&next)?.public()))
    };
    let post = |client: &Client, command: &Command, factor: Option<Value>| -> Result<Reply, String> {
        let bytes = contract::wire::base64(&engine::command::Command::encode(command).map_err(shown)?);
        let body = match factor {
            Some(factor) => json!({"command": bytes, "second_factor": factor}),
            None => json!({"command": bytes}),
        };
        server.send("POST", &format!("/v1/walls/{}/acts", client.wall), None, Some(&body))
    };
    let factor = |at: i64| -> Result<Value, String> { Ok(json!({"at": at, "proof": portal.proof_by(&portal.secret, contract::wire::Factor::hash(live.wall, at).map_err(shown)?)?})) };
    let now = i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?.as_micros()).map_err(shown)?;
    let _bare = post(&live, &begin(&live)?, None)?.applied("a live key begun with no second factor")?;
    let _old = post(&live, &begin(&live)?, Some(factor(now.saturating_sub(600_000_000))?))?.applied("a live key begun ten minutes after its factor")?;
    let _begun = post(&live, &begin(&live)?, Some(factor(now.saturating_sub(1_000_000))?))?.applied("a live key begun a second after its factor")?;
    let sandbox = Client::found(&server, "sandbox")?;
    let _sandbox = post(&sandbox, &begin(&sandbox)?, None)?.applied("a sandbox key begun with no factor")?;
    Ok(())
}

/// Bar 2: a sandbox wall's stored acts, run again in sequence on a fresh database under the same wall keys, make the same blocks,
/// paths and versions: the replay finds no difference over every act, a refused one among them.
#[test]
fn deterministic_a_sandbox_wall_replays_its_stored_acts_with_no_difference() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server, "sandbox")?;
    let note = client.declare_note(&server)?;
    for _each in 0..3 {
        let _started = client.start_agent(&server)?;
    }
    let value = base::fact::FactValue::text(base::text::parse("a note").map_err(shown)?).map_err(shown)?;
    let starting = Starting::of_version(&agent_kind(client.wall)?).map_err(shown)?.stating(active()?).stating(FactAsk::new(note, value, Stance::Assert));
    client.act(&server, &client.command("an agent stating a note")?.starting(starting))?.refused(409, "JG1205", "a refused act in the record")?;
    let proof = client.proof_on(&client.key, client.wall, contract::wire::Asked::Replay, client.wall)?;
    let replay = server.send("GET", &format!("/v1/walls/{}/replay", client.wall), Some(&proof), None)?;
    let acts = replay.body.get("acts").and_then(Value::as_u64);
    let findings = replay.body.get("findings").and_then(Value::as_array).map(Vec::len);
    if replay.status == 200 && acts == Some(6) && findings == Some(0) { Ok(()) } else { Err(format!("the replay: want 6 acts and no finding, got {replay:?}")) }
}

/// Bar 3: a product's walls are the walls whose founding acts were applied: each founding transaction the platform names reads back,
/// on its own wall, as applied by the developer's agent, and the organization's listing names the same project and live walls.
#[test]
fn ssot_a_products_walls_are_the_walls_its_founding_acts_founded() -> Result<(), String> {
    let server = Server::start()?;
    let portal = Portal::of(&server)?;
    let (developer, organization) = portal.start(&server, "first")?;
    let (project, project_body) = Client::issued(&server, "live")?;
    let (live, live_body) = Client::issued(&server, "live")?;
    let (sandbox, sandbox_body) = Client::issued(&server, "sandbox")?;
    let asked = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "ledger", "project": project_body, "live": live_body, "sandbox": sandbox_body});
    let made = portal.send(&server, "POST", "/v1/platform/products", Some(&asked))?;
    let foundings = made.body.get("foundings").ok_or_else(|| format!("no foundings in {made:?}"))?;
    for (place, client) in [("project", &project), ("live", &live), ("sandbox", &sandbox)] {
        let named = foundings.get(place).and_then(Value::as_str).ok_or_else(|| format!("no {place} founding in {made:?}"))?;
        let transaction = id::parse(named).map_err(shown)?;
        let outcome = client.outcome(&server, transaction)?;
        if outcome.status != 200 || outcome.text("outcome")? != "applied" || outcome.text("agent")? != client.agent.to_string() {
            return Err(format!("the {place} wall's founding: want applied by {}, got {outcome:?}", client.agent));
        }
    }
    let listed = portal.send(&server, "GET", &format!("/v1/platform/products?organization={organization}"), None)?;
    let text = |wall: Uuid| -> Result<String, String> { Ok(contract::wire::base64(&base::fact::FactValue::bytes(wall.as_bytes()).map_err(shown)?.encode())) };
    let products = listed.body.get("products").and_then(Value::as_array).ok_or_else(|| format!("no products in {listed:?}"))?;
    let first = products.first().ok_or_else(|| format!("no product listed in {listed:?}"))?;
    let shown_wall = |field: &str| first.get(field).and_then(|wall| wall.get("stated")).and_then(Value::as_str).map(String::from);
    if products.len() == 1 && shown_wall("project_wall") == Some(text(project.wall)?) && shown_wall("live_wall") == Some(text(live.wall)?) {
        Ok(())
    } else {
        Err(format!("the listing: want the product's project and live walls, got {listed:?}"))
    }
}

/// Bar 14: the cost of an act through the front (HTTP, a connection each, the proof checked by the writer) against the same act given
/// to `Writer::apply` in process, 60 starts each on a live wall, measured and printed (design.md 145: 1.2 to 1.5 times). Live's 100
/// requests a second hold the 60.
#[test]
fn load_an_act_through_http_against_writer_apply_measured() -> Result<(), String> {
    const ACTS: usize = 60;
    let server = Server::start()?;
    let client = Client::found(&server, "live")?;
    let mut sent = Vec::new();
    for _each in 0..ACTS {
        let (_unit, command) = client.agent_start("a start through http")?;
        sent.push(json!({"command": contract::wire::base64(&engine::command::Command::encode(&command).map_err(shown)?)}));
    }
    let path = format!("/v1/walls/{}/acts", client.wall);
    let began = std::time::Instant::now();
    for body in &sent {
        let _applied = server.send("POST", &path, None, Some(body))?.applied("a start through http")?;
    }
    let through_http = began.elapsed();
    let database = Database::create("direct")?;
    let direct = support::project::run(async {
        let key = support::project::sealer().key();
        let anchor = engine::walls::Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key);
        let walls = engine::walls::Walls::connect(database.url(), 8, engine::keys::empty(), anchor).await.map_err(shown)?;
        walls.migrate().await.map_err(shown)?;
        let wall = test_units::wall::Wall::found(&walls).await?;
        let mut commands = Vec::new();
        for _each in 0..ACTS {
            let starting = Starting::of_version(&wall.agent_kind()?).map_err(shown)?.stating(active()?);
            commands.push(wall.command("a start in process")?.starting(starting));
        }
        let began = std::time::Instant::now();
        for command in commands {
            test_units::wall::applied(wall.writer().apply(command).await, "a start in process")?;
        }
        let elapsed = began.elapsed();
        let _closed = wall.writer().close().await;
        Ok(elapsed)
    })?;
    let ratio = through_http.as_secs_f64() / direct.as_secs_f64();
    println!("bar 14: {ACTS} acts through http {through_http:?}, through Writer::apply {direct:?}, ratio {ratio:.2}");
    if ratio > 1.5 {
        return Err(format!("bar 14: the http act is {ratio:.2} times the in-process one, over the 1.5 bound design.md 145 states"));
    }
    Ok(())
}
