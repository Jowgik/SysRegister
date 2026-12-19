//! Bar 2 against a signed wall (ADR 0004): the front runs with a real head store, a wall founded on the sandbox has its heads signed by
//! the sealer this test is, and the replay route answers the wall's acts and no finding. A replay's database is a different store than
//! the live one, so its writer resumes against no head of the wall's; resuming against the live head store read the short fresh chain
//! as tampered and answered 500 JG720 (ChainNotIntact). Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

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
use test_units::wall::{STATE, active, shown, widest};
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
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-replay-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        // The key file holds the key of the sealer this test is, so the heads it signs are the heads the front's anchor accepts.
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
        Ok(Self { child, address, sealer_key, portal, sandbox, keys, _live: live })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON. The status and the JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), String> {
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
        Ok((status, serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))?))
    }

    /// The chain of `wall` in the sandbox database signed by the sealer this test is, as the separate sealer signs it (design.md E5): the
    /// number of heads written.
    fn seal(&self, wall: Uuid) -> Result<usize, String> {
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await.map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let walls = Walls::connect(self.sandbox.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let mut written = 0;
            for logged in walls.stored_chains().await.map_err(shown)? {
                if logged.wall() != wall {
                    continue;
                }
                match sealer.seal_log(logged.chain().map_err(shown)?, &mut store).await.map_err(shown)? {
                    Outcome::Signed(count) => written = usize::checked_add(written, count).ok_or(format!("the heads signed for {wall} pass usize"))?,
                    Outcome::Withheld(report) => return Err(format!("the sealer withheld the chain of {wall}: {report:?}")),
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
    fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key.0, KeyNamed::Agent => self.agent }, &self.key.1).map_err(shown)
    }

    fn signer(&self) -> Result<Signer, String> {
        let wall = self.wall;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(format!("key-{}", id::issue()))).map_err(shown)
    }

    fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, String> {
        let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.wall).declared("Agent", body).map_err(shown)?.1)
    }

    /// A sandbox wall issued by the front and founded by a first key of this client, as its own project.
    fn found(server: &Server) -> Result<Self, String> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.1, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?.1;
        let wall = id::parse(issued.get("wall").and_then(Value::as_str).ok_or_else(|| format!("no wall in {issued}"))?).map_err(shown)?;
        let mut client = Self { wall, origin: id::issue(), agent: id::issue(), action: id::issue(), key: (id::issue(), secret()) };
        let first = Starting::of_version(&client.agent_kind()?).map_err(shown)?;
        client.agent = first.unit();
        let public = client.origin_key()?.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
        let carried = Carried::declared(wall, &client.agent_kind()?, [&state]).map_err(shown)?;
        let mut founding = Founding::new(client.signer()?, String::from("founds the wall"), first, &carried).map_err(shown)?.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding).map_err(shown)?;
        let body = json!({
            "command": contract::wire::base64(&Command::encode(&command).map_err(shown)?),
            "key": {"origin": client.origin.to_string(), "id": client.key.0.to_string(), "agent": client.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        let target = format!("/v1/walls/{wall}/founding");
        let (status, reply) = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(client) } else { Err(format!("the founding: want applied, got {status} {reply}")) }
    }

    /// The command posted to the wall's acts route, which must be applied.
    fn act(&self, server: &Server, command: &Command, what: &str) -> Result<(), String> {
        let bytes = Command::encode(command).map_err(shown)?;
        let (status, reply) = server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"command": contract::wire::base64(&bytes)})))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {status} {reply}")) }
    }

    /// `GET /v1/walls/{wall}/replay`, signed by this client's key: the status and the JSON.
    fn replay(&self, server: &Server) -> Result<(u16, Value), String> {
        let key = self.origin_key()?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        let hash = contract::wire::Asked::Replay.hash(self.wall).map_err(shown)?;
        let received = Claim::new(&key, named, hash, trigger::claim::Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        server.send("GET", &format!("/v1/walls/{}/replay", self.wall), Some(&contract::wire::ProofBody::shown(&received)), None)
    }
}

/// Bar 2: the sealer signs the heads of a sandbox wall, and the replay of that wall answers every act it stored and no finding.
#[test]
fn deterministic_a_replay_of_a_wall_whose_heads_are_signed_answers_its_acts_and_no_finding() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let note = base::id::issue();
    let declaring = DeclaringCommand::new(client.signer()?, String::from("declares a note"))
        .map_err(shown)?
        .declaring(Declare::Fact(FactDeclaration::parse(&note.to_string(), &widest(FactType::Text)).map_err(shown)?));
    client.act(&server, &Command::from(declaring), "the declaration of a fact")?;
    for _each in 0..2 {
        let starting = Starting::of_version(&client.agent_kind()?).map_err(shown)?.stating(active()?);
        let command = Command::new(client.signer()?, String::from("starts an agent"), Vec::new()).map_err(shown)?.starting(starting);
        client.act(&server, &command, "the start of an agent")?;
    }
    let written = server.seal(client.wall)?;
    if written != 4 {
        return Err(format!("the sealer signed {written} heads for 4 acts"));
    }
    let (status, replay) = client.replay(&server)?;
    let acts = replay.get("acts").and_then(Value::as_u64);
    let findings = replay.get("findings").and_then(Value::as_array).map(Vec::len);
    if status == 200 && acts == Some(4) && findings == Some(0) { Ok(()) } else { Err(format!("the replay: want 4 acts and no finding, got {status} {replay}")) }
}
