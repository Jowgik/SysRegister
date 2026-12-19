//! A front that starts opens every wall its two databases hold (ADR 0005 section 9, piece 2; defect 53). Walls founded before the front
//! runs take acts from it, take them again from a second front on the same databases after the first is killed, and a wall whose key is
//! destroyed answers its own refusal (JG656) and leaves the others open. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

use engine::command::{Command, Starting};
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use test_units::wall::{Wall, active, shown};

/// The three databases a front runs on and the file of the sealer's public key, all of which outlive each front that runs on them.
struct Stores {
    sandbox: Database,
    live: Database,
    keys: Database,
    sealer_key: std::path::PathBuf,
    environment: [(&'static str, std::ffi::OsString); 3],
}

impl Drop for Stores {
    fn drop(&mut self) {
        if let Err(why) = std::fs::remove_file(&self.sealer_key) {
            eprintln!("the key file {:?} was not removed: {why}", self.sealer_key);
        }
    }
}

impl Stores {
    fn create() -> Result<Self, String> {
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-reopen-{}.key", base::id::issue()));
        let environment = support::head_store(&sealer_key)?;
        Ok(Self { sandbox: Database::create("sandbox")?, live: Database::create("live")?, keys: Database::create("keys")?, sealer_key, environment })
    }

    async fn key_store(&self) -> Result<KeyStore, String> {
        let store = KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?;
        store.migrate().await.map_err(shown)?;
        Ok(store)
    }

    /// An engine on `record` under the wall keys of these stores.
    async fn engine(&self, record: &Database) -> Result<Walls, String> {
        let service: Arc<dyn KeyService> = Arc::new(self.key_store().await?);
        let key = support::project::sealer().key();
        let walls = Walls::connect(record.url(), 2, service, Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)).await.map_err(shown)?;
        walls.migrate().await.map_err(shown)?;
        Ok(walls)
    }

    /// A wall founded on `record`, its writer closed: what an earlier run left behind.
    async fn founded(&self, record: &Database) -> Result<Wall, String> {
        let wall = Wall::found(&self.engine(record).await?).await?;
        let _unheard = wall.writer().close().await.map_err(shown)?;
        Ok(wall)
    }
}

/// The front's binary on `Stores`, killed when dropped.
struct Server {
    child: Child,
    address: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

impl Server {
    fn start(stores: &Stores) -> Result<Self, String> {
        let portal = trigger::key::OriginKey::new(|_named| base::id::issue(), &[9_u8; 32]).map_err(shown)?.public();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(stores.environment.clone())
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", stores.sandbox.url())
            .env("SREG_LIVE_URL", stores.live.url())
            .env("SREG_KEYS_URL", stores.keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut server = Self { child, address: String::new() };
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        server.address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(server)
    }

    /// The start of an agent on `wall`, posted to its acts route: the status and the JSON.
    fn act(&self, wall: &Wall) -> Result<(u16, Value), String> {
        let starting = Starting::of_version(&wall.agent_kind()?).map_err(shown)?.stating(active()?);
        let command = wall.command("starts an agent")?.starting(starting);
        let sent = json!({"command": contract::wire::base64(&Command::encode(&command).map_err(shown)?)}).to_string();
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let request = format!("POST /v1/walls/{}/acts HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{sent}", wall.id(), sent.len());
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok((status, serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))?))
    }

    fn applies(&self, wall: &Wall, what: &str) -> Result<(), String> {
        let (status, reply) = self.act(wall)?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {status} {reply}")) }
    }

    fn refuses(&self, wall: &Wall, code: &str, what: &str) -> Result<(), String> {
        let (status, reply) = self.act(wall)?;
        if status != 200 && reply.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want {code}, got {status} {reply}")) }
    }
}

#[test]
fn connected_a_front_that_starts_again_takes_acts_on_every_wall_of_its_two_databases() -> Result<(), String> {
    let stores = Stores::create()?;
    let (sandbox, live) = support::project::run(async { Ok((stores.founded(&stores.sandbox).await?, stores.founded(&stores.live).await?)) })?;
    for run in ["the first front", "the front started again"] {
        let server = Server::start(&stores)?;
        server.applies(&sandbox, &format!("{run}, the sandbox wall"))?;
        server.applies(&live, &format!("{run}, the live wall"))?;
    }
    Ok(())
}

#[test]
fn isolated_a_wall_whose_key_is_destroyed_answers_its_refusal_and_leaves_the_others_open() -> Result<(), String> {
    let stores = Stores::create()?;
    let (kept, destroyed) = support::project::run(async {
        let walls = (stores.founded(&stores.sandbox).await?, stores.founded(&stores.sandbox).await?);
        stores.key_store().await?.destroy(walls.1.id()).await.map_err(shown)?;
        Ok(walls)
    })?;
    let server = Server::start(&stores)?;
    server.applies(&kept, "the wall whose key is held")?;
    server.refuses(&destroyed, "JG656", "the wall whose key is destroyed")?;
    drop(server);
    // The sealer's read of the same database: the one wall's chain is read, the other's is named with its refusal.
    let logged = support::project::run(async { stores.engine(&stores.sandbox).await?.stored_chains().await.map_err(shown) })?;
    let mut came: Vec<(base::id::Uuid, &str)> = Vec::new();
    for each in logged {
        let wall = each.wall();
        came.push((wall, match each.chain() {
            Ok(_chain) => "read",
            Err(engine::refusal::Refusal::WallKeyUnavailable) => "key unavailable",
            Err(refused) => return Err(format!("the chain of {wall}: got {refused:?}")),
        }));
    }
    came.sort_unstable();
    let mut want = vec![(kept.id(), "read"), (destroyed.id(), "key unavailable")];
    want.sort_unstable();
    if came == want { Ok(()) } else { Err(format!("the chains of the sandbox: want {want:?}, got {came:?}")) }
}
