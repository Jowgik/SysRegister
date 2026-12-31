//! Bar 2 against a signed wall (ADR 0004): the front runs with a real head store, a wall founded on the sandbox has its heads signed by
//! the sealer this test is, and the replay route answers the wall's acts and no finding. A replay's database is a different store than
//! the live one, so its writer resumes against no head of the wall's; resuming against the live head store read the short fresh chain
//! as tampered and answered 500 JG720 (`ChainNotIntact`). Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use engine::command::{Command, Declare, DeclaringCommand, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::keys::{KeyService, KeyStore};
use engine::kind_rules::carried::Carried;
use engine::walls::{Anchor, Walls};
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use test_units::wall::{STATE, active, widest};
use trigger::claim::{Claim, Named, Signer};
use trigger::key::{KeyNamed, OriginKey};

/// The front's binary on three databases, with a head store the test is the sealer of; killed, then its databases dropped, at the end.
struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    /// The secret the front's portal key is of: the portal's proof of a request is made with it (`support::project::Portal`).
    portal: Vec<u8>,
    sandbox: Database,
    keys: Database,
    _live: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_file(&self.sealer_key);
    }
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

impl Server {
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-replay-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        // The key file holds the key of the sealer this test is, so the heads it signs are the heads the front's anchor accepts.
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, sandbox, keys, _live: live })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON. The status and the JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), Failure> {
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
        Ok((status, serde_json::from_str(text).map_err(|why| Failure::from(why).within(text))?))
    }

    /// The chain of `wall` in the sandbox database signed by the sealer this test is, as the separate sealer signs it (design.md E5): the
    /// number of heads written.
    fn seal(&self, wall: Uuid) -> Result<usize, Failure> {
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
            let walls = Walls::connect(self.sandbox.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
            let mut written = 0;
            for logged in walls.stored_chains().await? {
                if logged.wall() != wall {
                    continue;
                }
                match sealer.seal_log(logged.chain()?, &mut store).await? {
                    Outcome::Signed(count) => written = usize::checked_add(written, count).ok_or_else(|| Failure::overflow("the heads signed").within(&wall))?,
                    Outcome::Withheld(report) => return Err(Failure::missing("signature of the chain", &report).within(&wall)),
                }
            }
            Ok(written)
        })
    }
}

/// A developer's side of a sandbox wall: its id, the origin and agent its key belongs to and the key it signs with.
struct Client {
    wall: Uuid,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: (Uuid, Vec<u8>),
}

impl Client {
    fn origin_key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key.0, KeyNamed::Agent => self.agent }, &self.key.1)?)
    }

    fn signer(&self) -> Result<Signer, Failure> {
        let wall = self.wall;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Ok(Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(format!("key-{}", id::issue())))?)
    }

    fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, Failure> {
        let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)?;
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.wall).declared("Agent", body)?.1)
    }

    /// A sandbox wall issued by the front and founded by a first key of this client, as its own project.
    fn found(server: &Server) -> Result<Self, Failure> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.1, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?.1;
        let wall = id::parse(issued.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?;
        let mut client = Self { wall, origin: id::issue(), agent: id::issue(), action: id::issue(), key: (id::issue(), secret()) };
        let first = Starting::of_version(&client.agent_kind()?)?;
        client.agent = first.unit();
        let public = client.origin_key()?.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(&FactType::Text))?;
        let carried = Carried::declared(wall, &client.agent_kind()?, [&state])?;
        let mut founding = Founding::new(client.signer()?, String::from("founds the wall"), first, &carried)?.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding)?;
        let body = json!({
            "command": contract::wire::base64(&Command::encode(&command)?),
            "key": {"origin": client.origin.to_string(), "id": client.key.0.to_string(), "agent": client.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        let target = format!("/v1/walls/{wall}/founding");
        let (status, reply) = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(client) } else { Err(Failure::unequal("the status and the outcome of the founding", &(200, "applied"), &(status, reply))) }
    }

    /// The command posted to the wall's acts route, which must be applied.
    fn act(&self, server: &Server, command: &Command, what: &str) -> Result<(), Failure> {
        let bytes = Command::encode(command)?;
        let (status, reply) = server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"command": contract::wire::base64(&bytes)})))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(Failure::unequal("the status and the outcome", &(200, "applied"), &(status, reply)).within(what)) }
    }

    /// `GET /v1/walls/{wall}/replay`, signed by this client's key: the status and the JSON.
    fn replay(&self, server: &Server) -> Result<(u16, Value), Failure> {
        let key = self.origin_key()?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        let hash = contract::wire::Asked::Replay.hash(self.wall)?;
        let received = Claim::new(&key, named, hash, trigger::claim::Custom::Absent)?.sign(&key)?;
        server.send("GET", &format!("/v1/walls/{}/replay", self.wall), Some(&contract::wire::ProofBody::shown(&received)), None)
    }
}

/// Bar 2: the sealer signs the heads of a sandbox wall, and the replay of that wall answers every act it stored and no finding.
#[test]
fn deterministic_a_replay_of_a_wall_whose_heads_are_signed_answers_its_acts_and_no_finding() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let note = id::issue();
    let declaring = DeclaringCommand::new(client.signer()?, String::from("declares a note"))?
        .declaring(Declare::Fact(FactDeclaration::parse(&note.to_string(), &widest(&FactType::Text))?));
    client.act(&server, &Command::from(declaring), "the declaration of a fact")?;
    for _each in 0_u8..2_u8 {
        let starting = Starting::of_version(&client.agent_kind()?)?.stating(active()?);
        let command = Command::new(client.signer()?, String::from("starts an agent"), Vec::new())?.starting(starting);
        client.act(&server, &command, "the start of an agent")?;
    }
    let written = server.seal(client.wall)?;
    if written != 4 {
        return Err(Failure::unequal("the heads the sealer signed for 4 acts", &4, &written));
    }
    let (status, replay) = client.replay(&server)?;
    let acts = replay.get("acts").and_then(Value::as_u64);
    let findings = replay.get("findings").and_then(Value::as_array).map(Vec::len);
    if status == 200 && acts == Some(4) && findings == Some(0) { Ok(()) } else { Err(Failure::unequal("the status, the acts and the findings of the replay", &(200, 4, 0), &(status, replay))) }
}
