//! `jowgik found-under` and `jowgik deploy` against the front over real HTTP (ADR 0005 section 5): a project wall is founded by a key made
//! here, a sandbox wall is founded under it from the project's sealed Agent act, and a definitions file is deployed to the sandbox wall by
//! the command: it declares the file's kind in the project, waits for the sealer (which the test is) and, run again, moves the wall. The
//! front's binary is started by the test on databases of its own, as crates/cli/tests/cli.rs starts it. Every refusal is asserted by its
//! exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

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
            let status = std::process::Command::new(env!("CARGO")).args(["build", "--locked", "-p", "front", "--bin", "sreg-front"]).current_dir(env!("CARGO_MANIFEST_DIR")).status().map_err(shown)?;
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
        if !self.success && err.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want exit nonzero with {code}, got {self:?}")) }
    }
}

fn jowgik(args: &[&str]) -> Result<Ran, String> {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_jowgik")).args(args).stdin(Stdio::null()).output().map_err(shown)?;
    Ok(Ran { success: output.status.success(), out: String::from_utf8(output.stdout).map_err(shown)?, err: String::from_utf8(output.stderr).map_err(shown)? })
}

fn text(value: &Value, field: &str) -> Result<String, String> {
    value.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("no text {field} in {value}"))
}

/// A folder of one test's files, which the OS's temporary folder holds.
struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("jowgik-cli-deploy-{}", id::issue()));
        std::fs::create_dir(&path).map_err(shown)?;
        Ok(Self { path })
    }

    fn file(&self, name: &str) -> Result<String, String> {
        self.path.join(name).to_str().map(String::from).ok_or_else(|| String::from("a path is not text"))
    }
}

/// The front's binary on three databases, with a head store the test is the sealer of; killed, then its databases dropped, at the end.
struct Server {
    child: Child,
    address: String,
    /// The portal's key file, whose public half the front was started with: the portal's proof of a request is made with it
    /// (`support::project::Portal`).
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
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let portal = folder.file("portal.key")?;
        let made = jowgik(&["keys", "new", "--out", &portal])?.json()?;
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
        Ok(Self { child, address, portal, folder, _sandbox: sandbox, live, keys })
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, its body as JSON.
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

    /// A wall issued in `environment` and founded by the founding `jowgik` printed for it: the wall.
    fn founded(&self, issued: &str, founding: &Value) -> Result<(), String> {
        let portal = support::project::Portal::of_file(&self.send("GET", "/v1/platform", None, None)?.1, Path::new(&self.portal))?;
        let (target, body) = (format!("/v1/walls/{issued}/founding"), json!({"command": founding.get("command"), "key": founding.get("key")}));
        let (status, reply) = self.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("the founding of {issued}: want applied, got {status} {reply}")) }
    }

    fn issued(&self, environment: &str) -> Result<String, String> {
        let portal = support::project::Portal::of_file(&self.send("GET", "/v1/platform", None, None)?.1, Path::new(&self.portal))?;
        let asked = json!({"environment": environment});
        let (_status, reply) = self.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        text(&reply, "wall")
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
}

/// The definitions file of one entity kind.
fn notes() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": only});
    json!({"kinds": [{
        "name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft",
        "steps": [{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}],
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))},
            {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))},
        ],
    }]})
    .to_string()
}

/// A project founded by a key made here and a sandbox wall founded under it by `found-under`, the sealer signing the project's chain between.
struct Product {
    server: Server,
    key: String,
    project: String,
    sandbox: String,
    file: String,
}

impl Product {
    fn made() -> Result<Self, String> {
        let server = Server::start()?;
        let key = server.folder.file("dev.key")?;
        let _made = jowgik(&["keys", "new", "--out", &key])?.json()?;
        let project = server.issued("live")?;
        server.founded(&project, &jowgik(&["found", "--key", &key, "--wall", &project])?.json()?)?;
        let _signed = server.seal(&project)?;
        let sandbox = server.issued("sandbox")?;
        let under = jowgik(&["found-under", "--key", &key, "--wall", &sandbox, "--project", &project, "--front", &server.url()])?.json()?;
        server.founded(&sandbox, &under)?;
        let file = server.folder.file("jowgik.definitions.json")?;
        std::fs::write(&file, notes()).map_err(shown)?;
        Ok(Self { server, key, project, sandbox, file })
    }

    /// `jowgik deploy` of the file to `to` on the sandbox wall.
    fn deploy(&self, to: &str) -> Result<Ran, String> {
        jowgik(&["deploy", "--key", &self.key, "--file", &self.file, "--to", to, "--front", &self.server.url(), "--project", &self.project, "--wall", &self.sandbox])
    }
}

/// The deploy declares in the project and then waits for the sealer; once the project's chain is signed, run again, it moves the wall and
/// reports done; run a third time it has nothing to apply.
#[test]
fn correct_a_deploy_by_the_command_declares_waits_for_the_sealer_then_moves_the_wall() -> Result<(), String> {
    let product = Product::made()?;
    let first = product.deploy("sandbox")?.json()?;
    let applied = |reply: &Value| reply.get("applied").and_then(Value::as_array).map(Vec::len);
    if first.get("done") != Some(&json!(false)) || applied(&first) != Some(3) || first.get("sealing") != Some(&json!(["Note"])) {
        return Err(format!("want 3 acts applied and the kind waiting for the sealer, got {first}"));
    }
    let _signed = product.server.seal(&product.project)?;
    let second = product.deploy("sandbox")?.json()?;
    if second.get("done") != Some(&json!(true)) || applied(&second) != Some(1) {
        return Err(format!("want the move applied and done, got {second}"));
    }
    let third = product.deploy("sandbox")?.json()?;
    if third.get("done") == Some(&json!(true)) && applied(&third) == Some(0) { Ok(()) } else { Err(format!("want nothing to apply, got {third}")) }
}

/// An environment that is neither sandbox nor production is refused TargetUnknown (JG1533), and a file the command cannot read DefinitionsUnread.
#[test]
fn correct_an_unknown_environment_and_an_unread_file_are_refused() -> Result<(), String> {
    let product = Product::made()?;
    product.deploy("staging")?.failed("JG1533", "an environment of no name the front knows")?;
    let missing = product.server.folder.file("none.json")?;
    jowgik(&["deploy", "--key", &product.key, "--file", &missing, "--to", "sandbox", "--front", &product.server.url(), "--project", &product.project, "--wall", &product.sandbox])?.failed("JG1610", "a file that is not there")
}

/// `found-under` before the sealer signed the project's chain is refused by the front with its code, JG1531, and founds nothing.
#[test]
fn correct_found_under_before_the_project_is_sealed_is_refused() -> Result<(), String> {
    let server = Server::start()?;
    let key = server.folder.file("dev.key")?;
    let _made = jowgik(&["keys", "new", "--out", &key])?.json()?;
    let project = server.issued("live")?;
    server.founded(&project, &jowgik(&["found", "--key", &key, "--wall", &project])?.json()?)?;
    let sandbox = server.issued("sandbox")?;
    jowgik(&["found-under", "--key", &key, "--wall", &sandbox, "--project", &project, "--front", &server.url()])?.failed("JG1609", "a project whose chain no sealer has signed")
}
