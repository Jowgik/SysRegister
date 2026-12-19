//! The `jowgik` binary against the front over real HTTP (ADR 0005 sections 4 and 8): the front's binary is started by each test on two
//! databases of its own on the Postgres `DATABASE_URL` names, as crates/front/tests/front.rs starts it; every command, claim and proof
//! is made by `jowgik` from its key files and posted by the test as the portal or a developer posts it. Every refusal is asserted by
//! its exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.
//!
//! Bars not held here, each with its reason: compatibility (12), the binary prints the wire form whose contract version the front's
//! own test holds; mutant, no mutant run covers this lane's crate yet; load (14), the binary makes bytes once per call and the
//! front's cost is measured by the front's own load test.

use base::id::{self, Uuid};
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, OnceLock};
use support::database::Database;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// The front's binary, built once per test run by the workspace's own cargo: a test of another package is not given its path.
fn front_binary() -> Result<PathBuf, String> {
    static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let status = std::process::Command::new(env!("CARGO"))
                .args(["build", "--locked", "-p", "front", "--bin", "sreg-front"])
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .status()
                .map_err(shown)?;
            if !status.success() {
                return Err(format!("the front's binary was not built: {status}"));
            }
            let dir = Path::new(env!("CARGO_BIN_EXE_jowgik")).parent().ok_or_else(|| String::from("the jowgik binary has no folder"))?;
            Ok(dir.join("sreg-front"))
        })
        .clone()
}

/// One run of `jowgik`: whether it exited 0, and what it printed on stdout and stderr.
#[derive(Debug)]
struct Ran {
    success: bool,
    out: String,
    err: String,
}

impl Ran {
    /// The JSON a run that exited 0 printed.
    fn json(&self) -> Result<Value, String> {
        if self.success { serde_json::from_str(&self.out).map_err(|why| format!("{why}: {self:?}")) } else { Err(format!("jowgik failed: {self:?}")) }
    }

    /// The run must have exited nonzero with this code on stderr.
    fn failed(&self, code: &str, what: &str) -> Result<(), String> {
        let err: Value = serde_json::from_str(&self.err).map_err(|why| format!("{what}: stderr is no JSON ({why}): {self:?}"))?;
        if !self.success && err.get("code").and_then(Value::as_str) == Some(code) && err.get("message").and_then(Value::as_str).is_some() {
            Ok(())
        } else {
            Err(format!("{what}: want exit nonzero with {code}, got {self:?}"))
        }
    }
}

fn jowgik(args: &[&str], stdin: &[u8]) -> Result<Ran, String> {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_jowgik")).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(shown)?;
    let mut input = child.stdin.take().ok_or_else(|| String::from("jowgik has no stdin"))?;
    input.write_all(stdin).map_err(shown)?;
    drop(input);
    let output = child.wait_with_output().map_err(shown)?;
    Ok(Ran { success: output.status.success(), out: String::from_utf8(output.stdout).map_err(shown)?, err: String::from_utf8(output.stderr).map_err(shown)? })
}

fn printed(args: &[&str]) -> Result<Value, String> {
    jowgik(args, &[])?.json()
}

fn text(value: &Value, field: &str) -> Result<String, String> {
    value.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no text {field} in {value}"))
}

/// A folder of key files of one test, removed with it.
struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("jowgik-cli-{}", id::issue()));
        std::fs::create_dir(&path).map_err(shown)?;
        Ok(Self { path })
    }

    fn file(&self, name: &str) -> Result<String, String> {
        self.path.join(name).to_str().map(String::from).ok_or_else(|| String::from("a key path is not text"))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.path);
    }
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want {status} {code}, got {self:?}")) }
    }

    fn applied(&self, what: &str) -> Result<String, String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") { text(&self.body, "transaction") } else { Err(format!("{what}: want applied, got {self:?}")) }
    }
}

/// The front's binary on two fresh databases, the portal's key file placed on its platform wall; killed, then its databases dropped,
/// when the test ends.
struct Server {
    child: Child,
    address: String,
    portal: String,
    folder: Folder,
    _sandbox: Database,
    live: Database,
    keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

impl Server {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let folder = Folder::new()?;
        let sealer_key = folder.path.join("sealer.key");
        let environment = support::head_store(&sealer_key)?;
        // The sealer this test is: the front reads heads signed by the project scene's sealer, so the test seals a project's chain (`seal`).
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let portal = folder.file("portal.key")?;
        let made = printed(&["keys", "new", "--out", &portal])?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", text(&made, "public")?)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        let server = Self { child, address, portal, folder, _sandbox: sandbox, live, keys };
        let platform = server.send("GET", "/v1/platform", None, "")?.body;
        let (wall, origin, key, agent, action) = (text(&platform, "wall")?, text(&platform, "origin")?, text(&platform, "key")?, text(&platform, "agent")?, text(&platform, "action")?);
        let _placed = printed(&["keys", "place", "--key", &server.portal, "--wall", &wall, "--origin", &origin, "--id", &key, "--agent", &agent, "--action", &action])?;
        Ok(server)
    }

    /// One request over its own connection: `proof` in the `jowgik-proof` header, the body `sent` as it is (empty for none).
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, sent: &str) -> Result<Reply, String> {
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(sent);
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, body) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok(Reply { status, body: serde_json::from_str(body).map_err(|why| format!("{why}: {body:?}"))? })
    }

    fn post(&self, path: &str, body: &Value) -> Result<Reply, String> {
        self.send("POST", path, None, &body.to_string())
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// The chain of `wall` in the live database signed by the sealer this test is, as the separate sealer signs it (design.md E5).
    fn seal(&self, wall: &str) -> Result<usize, String> {
        let wall: Uuid = id::parse(wall).map_err(shown)?;
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await.map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let walls = Walls::connect(self.live.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let reopened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let chain = walls.stored_chain(opened.writer().map_err(shown)?).await.map_err(shown)?;
            match sealer.seal_log(chain, &mut store).await.map_err(shown)? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(format!("the sealer withheld the chain of {wall}: {report:?}")),
            }
        })
    }

    /// A wall issued in `environment` and founded by `founding` as `jowgik` printed it: the wall and what it printed.
    fn founded(&self, environment: &str, founding: impl Fn(&str) -> Result<Value, String>) -> Result<(String, Value), String> {
        let portal = support::project::Portal::of_file(&self.send("GET", "/v1/platform", None, "")?.body, std::path::Path::new(&self.portal))?;
        let asked = json!({"environment": environment});
        let issued = self.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), &asked.to_string())?;
        let wall = text(&issued.body, "wall")?;
        let printed = founding(&wall)?;
        let body = json!({"command": printed.get("command"), "key": printed.get("key")});
        let target = format!("/v1/walls/{wall}/founding");
        let founded = self.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), &body.to_string())?;
        let _transaction = founded.applied("the founding act")?;
        let prefix = if environment == "live" { "sreg_key_prod_" } else { "sreg_key_test_" };
        if text(&founded.body, "key")?.starts_with(prefix) { Ok((wall, printed)) } else { Err(format!("the first key's name: want {prefix}, got {founded:?}")) }
    }

    /// A project founded by `key` through `jowgik found` in the live environment, its chain signed by the sealer, and a wall of
    /// `environment` founded under it by `jowgik found-under` (design.md 4.7: a wall holds business data only under a project whose
    /// kinds it moved to): the project, the wall and what `found-under` printed.
    fn found(&self, key: &str, environment: &str) -> Result<(String, String, Value), String> {
        let (project, _founding) = self.founded("live", |project| printed(&["found", "--key", key, "--wall", project]))?;
        let _signed = self.seal(&project)?;
        let (wall, founding) = self.founded(environment, |wall| printed(&["found-under", "--key", key, "--wall", wall, "--project", &project, "--front", &self.url()]))?;
        Ok((project, wall, founding))
    }
}

fn micros_now() -> Result<i64, String> {
    i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?.as_micros()).map_err(shown)
}

/// ADR 0005 section 8 through the binary (bars 4 and 10): a key made on this machine founds a sandbox wall, a unit is started, its
/// state read back, and the start's outcome names its transaction and the agent the founding made.
#[test]
fn connected_a_key_made_here_founds_a_wall_starts_a_unit_reads_it_back_and_its_outcome_names_the_agent() -> Result<(), String> {
    let server = Server::start()?;
    let dev = server.folder.file("dev.key")?;
    let _made = printed(&["keys", "new", "--out", &dev])?;
    let (project, wall, founding) = server.found(&dev, "sandbox")?;
    let agent = founding.get("key").map(|key| text(key, "agent")).ok_or_else(|| format!("no key in {founding}"))??;
    let start = printed(&["start", "--key", &dev, "--wall", &wall, "--project", &project])?;
    let transaction = server.post(&format!("/v1/walls/{wall}/acts"), &json!({"command": start.get("command")}))?.applied("the start")?;
    let read = printed(&["read", "--key", &dev, "--wall", &wall, "--unit", &text(&start, "unit")?])?;
    let back = server.post(&format!("/v1/walls/{wall}/reads"), &read)?;
    let state = base::fact::FactValue::text("active").map_err(shown)?;
    let want = json!([{"attribute": "01950000-0000-7000-8000-000000000c01", "value": contract::wire::base64(&state.encode())}]);
    let facts: Vec<Value> = back.body.get("facts").and_then(Value::as_array).ok_or_else(|| format!("no facts in {back:?}"))?.iter().map(|fact| json!({"attribute": fact.get("attribute"), "value": fact.get("value")})).collect();
    if back.status != 200 || Value::Array(facts.clone()) != want {
        return Err(format!("the unit's facts: want {want}, got {facts:?} in {back:?}"));
    }
    let proof = printed(&["outcome", "--key", &dev, "--wall", &wall, "--transaction", &transaction])?;
    let outcome = server.send("GET", &format!("/v1/walls/{wall}/outcomes/{transaction}"), proof.get("proof"), "")?;
    if outcome.status == 200 && text(&outcome.body, "outcome")? == "applied" && text(&outcome.body, "transaction")? == transaction && text(&outcome.body, "agent")? == agent {
        Ok(())
    } else {
        Err(format!("the outcome: want applied of {transaction} by {agent}, got {outcome:?}"))
    }
}

/// Bar 6 and bar 11: `sign-platform`'s proof of a platform request is accepted by POST /v1/platform/developer, and a proof made over
/// a body one byte from the body sent is refused ProofDoesNotMatch (JG411).
#[test]
fn enforced_a_platform_proof_is_accepted_and_one_body_byte_changed_is_refused_jg411() -> Result<(), String> {
    let server = Server::start()?;
    let (body, changed) = (r#"{"account":"first","organization":"first's organization"}"#, r#"{"account":"firsu","organization":"first's organization"}"#);
    let sign = || -> Result<Value, String> { jowgik(&["sign-platform", "--key", &server.portal, "--method", "POST", "--path", "/v1/platform/developer"], body.as_bytes())?.json() };
    server.send("POST", "/v1/platform/developer", Some(&sign()?), changed)?.refused(403, "JG411", "a body one byte from the body signed")?;
    let started = server.send("POST", "/v1/platform/developer", Some(&sign()?), body)?;
    let developer = text(&started.body, "developer")?;
    // The developer the signed body started: its account fact on the platform wall reads "first", the account the body names.
    let platform = server.send("GET", "/v1/platform", None, "")?.body;
    let wall = text(&platform, "wall")?;
    let read = printed(&["read", "--key", &server.portal, "--wall", &wall, "--unit", &developer])?;
    let back = server.post(&format!("/v1/walls/{wall}/reads"), &read)?;
    let account = base::fact::FactValue::text("first").map_err(shown)?;
    let want = contract::wire::base64(&account.encode());
    let attribute = contract::attributes::ACCOUNT.to_string();
    let facts = back.body.get("facts").and_then(Value::as_array).ok_or_else(|| format!("no facts in {back:?}"))?;
    let found = facts.iter().any(|fact| {
        fact.get("attribute").and_then(Value::as_str) == Some(attribute.as_str()) && fact.get("value").and_then(Value::as_str) == Some(want.as_str())
    });
    if back.status != 200 || !found {
        return Err(format!("the developer {developer} of the signed body: want its account fact \"first\" as {want}, got {facts:?} in {back:?}"));
    }
    if started.status == 200 && text(&started.body, "developer").is_ok() { Ok(()) } else { Err(format!("the signed start: want 200 naming the developer, got {started:?}")) }
}

/// ADR 0005 section 2 (bar 6; founder, 2026-11-27: a second factor is not required): a live key begun with `factor`'s proof made a
/// second after the factor is applied; begun with one made six minutes before, it is applied too.
#[test]
fn enforced_a_live_begin_key_with_a_fresh_factor_is_applied_and_an_old_one_is_applied_too() -> Result<(), String> {
    let server = Server::start()?;
    let dev = server.folder.file("dev.key")?;
    let _made = printed(&["keys", "new", "--out", &dev])?;
    let (project, wall, _founding) = server.found(&dev, "live")?;
    let now = micros_now()?;
    let begin = |name: &str, at: i64| -> Result<Reply, String> {
        let added = server.folder.file(name)?;
        let _made = printed(&["keys", "new", "--out", &added])?;
        let command = printed(&["begin-key", "--key", &dev, "--wall", &wall, "--new", &added])?;
        let factor = printed(&["factor", "--key", &server.portal, "--wall", &wall, "--at", &at.to_string()])?;
        server.post(&format!("/v1/walls/{wall}/acts"), &json!({"command": command.get("command"), "second_factor": factor}))
    };
    let _old = begin("old.key", now.saturating_sub(360_000_000))?.applied("a live key begun six minutes after its factor")?;
    let _begun = begin("fresh.key", now.saturating_sub(1_000_000))?.applied("a live key begun a second after its factor")?;
    // The begun key signs on the wall: a start of its own is applied.
    let start = printed(&["start", "--key", &server.folder.file("fresh.key")?, "--wall", &wall, "--project", &project])?;
    let _started = server.post(&format!("/v1/walls/{wall}/acts"), &json!({"command": start.get("command")}))?.applied("a start signed by the begun key")?;
    Ok(())
}

/// Bar 2: the same input with the same claim id signs the same bytes (Ed25519 is deterministic and no time is read); another claim id
/// signs other bytes.
#[test]
fn deterministic_the_same_input_and_claim_id_sign_the_same_bytes() -> Result<(), String> {
    let folder = Folder::new()?;
    let key = folder.file("portal.key")?;
    let (wall, origin, id, agent, action) = (id::issue().to_string(), id::issue().to_string(), id::issue().to_string(), id::issue().to_string(), id::issue().to_string());
    let _made = printed(&["keys", "new", "--out", &key, "--wall", &wall, "--origin", &origin, "--id", &id, "--agent", &agent, "--action", &action])?;
    let (claim, other) = (id::issue().to_string(), id::issue().to_string());
    let body = br#"{"account":"first","organization":"first's organization"}"#;
    let platform = |claim: &str| jowgik(&["sign-platform", "--key", &key, "--method", "POST", "--path", "/v1/platform/developer", "--claim", claim], body);
    let factor = |claim: &str| jowgik(&["factor", "--key", &key, "--wall", &wall, "--at", "1700000000000000", "--claim", claim], &[]);
    let read = |claim: &str| jowgik(&["read", "--key", &key, "--wall", &wall, "--unit", &id, "--claim", claim], &[]);
    same("sign-platform", &claim, &other, platform)?;
    same("factor", &claim, &other, factor)?;
    same("read", &claim, &other, read)
}

/// `made` with `claim` twice prints the same bytes, and with `other` other bytes.
fn same(what: &str, claim: &str, other: &str, made: impl Fn(&str) -> Result<Ran, String>) -> Result<(), String> {
    let (first, again, another) = (made(claim)?.json()?, made(claim)?.json()?, made(other)?.json()?);
    if first == again && first != another { Ok(()) } else { Err(format!("{what}: want the same bytes for one claim and others for another, got {first}, {again}, {another}")) }
}

/// Bar 15, the privacy of keys: a key file is made with mode 0600 and is never written over; neither `keys new` nor `found` prints its
/// secret; a second `keys new` to the same file is refused KeyFileUnwritten (JG1602) and leaves the file as it was.
#[cfg(unix)]
#[test]
fn private_a_key_file_is_mode_0600_never_printed_and_never_written_over() -> Result<(), String> {
    let folder = Folder::new()?;
    let key = folder.file("dev.key")?;
    let made = jowgik(&["keys", "new", "--out", &key], &[])?;
    let held: Value = serde_json::from_str(&std::fs::read_to_string(&key).map_err(shown)?).map_err(shown)?;
    let secret = text(&held, "secret")?;
    let found = jowgik(&["found", "--key", &key, "--wall", &id::issue().to_string()], &[])?;
    let mode = std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&key).map_err(shown)?.permissions()) & 0o777;
    let mut keys: Vec<String> = made.json()?.as_object().ok_or_else(|| format!("keys new printed no object: {made:?}"))?.keys().cloned().collect();
    keys.sort();
    if mode != 0o600 || keys != ["agent", "id", "origin", "public"] || [&made, &found].iter().any(|ran| ran.out.contains(&secret) || ran.err.contains(&secret)) || !found.success {
        return Err(format!("want mode 600, the public half and ids only, no secret printed: mode {mode:o}, {made:?}, {found:?}"));
    }
    let before = std::fs::read_to_string(&key).map_err(shown)?;
    jowgik(&["keys", "new", "--out", &key], &[])?.failed("JG1602", "a key made over an existing file")?;
    if std::fs::read_to_string(&key).map_err(shown)? == before { Ok(()) } else { Err(String::from("a refused keys new changed the existing key file")) }
}

/// A key not placed on a wall signs nothing there (KeyWallUnknown, JG1605), and arguments of no command are refused (Usage, JG1600).
#[test]
fn enforced_a_key_signs_only_on_a_wall_it_is_placed_on_jg1605() -> Result<(), String> {
    let folder = Folder::new()?;
    let key = folder.file("dev.key")?;
    let _made = printed(&["keys", "new", "--out", &key])?;
    let wall = id::issue().to_string();
    let project = id::issue().to_string();
    jowgik(&["start", "--key", &key, "--wall", &wall, "--project", &project], &[])?.failed("JG1605", "a start on a wall the key was not placed on")?;
    jowgik(&["start", "--key", &key, "--wall"], &[])?.failed("JG1600", "a flag with no value")?;
    let _founded = printed(&["found", "--key", &key, "--wall", &wall])?;
    let started = printed(&["start", "--key", &key, "--wall", &wall, "--project", &project])?;
    id::parse(&text(&started, "unit")?).map(|_unit: Uuid| ()).map_err(shown)
}
