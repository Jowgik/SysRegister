//! `jowgik found-under` and `jowgik deploy` against the front over real HTTP (ADR 0005 section 5): a project wall is founded by a key made
//! here, a sandbox wall is founded under it from the project's sealed Agent act, and a definitions file is deployed to the sandbox wall by
//! the command: it declares the file's kind in the project, waits for the sealer (which the test is) and, run again, moves the wall. The
//! front's binary is started by the test on databases of its own, as crates/cli/tests/cli.rs starts it. Every refusal is asserted by its
//! exact code. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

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
use support::failure::Failure;

/// The front's binary, built once per test run by the workspace's own cargo: a test of another package is not given its path.
fn front_binary() -> Result<PathBuf, Failure> {
    static BUILT: OnceLock<Result<PathBuf, Failure>> = OnceLock::new();
    let built = || {
        let status = std::process::Command::new(env!("CARGO")).args(["build", "--locked", "-p", "front", "--bin", "sreg-front"]).current_dir(env!("CARGO_MANIFEST_DIR")).status()?;
        if !status.success() {
            return Err(Failure::missing("built binary of the front", &status));
        }
        let own = Path::new(env!("CARGO_BIN_EXE_jowgik"));
        Ok(own.parent().ok_or_else(|| Failure::missing("folder of the jowgik binary", own))?.join("sreg-front"))
    };
    match BUILT.get_or_init(built) {
        Ok(binary) => Ok(binary.clone()),
        Err(why) => Err(Failure::missing("built binary of the front", why)),
    }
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
    fn json(&self) -> Result<Value, Failure> {
        if self.success { serde_json::from_str(&self.out).map_err(|why| Failure::from(why).within(self)) } else { Err(Failure::missing("success of jowgik", self)) }
    }

    /// The run must have exited nonzero with this code on stderr.
    fn failed(&self, code: &str, what: &str) -> Result<(), Failure> {
        let err: Value = serde_json::from_str(&self.err).map_err(|why| Failure::from(why).within(self).within(what))?;
        if !self.success && err.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the code of an exit that is not 0", code, self).within(what)) }
    }
}

fn jowgik(args: &[&str]) -> Result<Ran, Failure> {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_jowgik")).args(args).stdin(Stdio::null()).output()?;
    Ok(Ran { success: output.status.success(), out: std::str::from_utf8(&output.stdout)?.to_owned(), err: std::str::from_utf8(&output.stderr)?.to_owned() })
}

fn text(value: &Value, field: &str) -> Result<String, Failure> {
    value.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text", value).within(field))
}

/// A folder of one test's files, which the OS's temporary folder holds.
struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Result<Self, Failure> {
        let path = std::env::temp_dir().join(format!("jowgik-cli-deploy-{}", id::issue()));
        std::fs::create_dir(&path).map_err(|why| Failure::file(&path, why))?;
        Ok(Self { path })
    }

    fn file(&self, name: &str) -> Result<String, Failure> {
        self.path.join(name).to_str().map(String::from).ok_or_else(|| Failure::missing("text in a file's path", &self.path))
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
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let folder = Folder::new()?;
        let sealer_key = folder.path.join("sealer.key");
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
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
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, portal, folder, _sandbox: sandbox, live, keys })
    }

    fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, its body as JSON.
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

    /// A wall issued in `environment` and founded by the founding `jowgik` printed for it: the wall.
    fn founded(&self, issued: &str, founding: &Value) -> Result<(), Failure> {
        let portal = support::project::Portal::of_file(&self.send("GET", "/v1/platform", None, None)?.1, Path::new(&self.portal))?;
        let (target, body) = (format!("/v1/walls/{issued}/founding"), json!({"command": founding.get("command"), "key": founding.get("key")}));
        let (status, reply) = self.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if status == 200 && reply.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(Failure::unequal("the founding", &(200, "applied"), &(status, &reply)).within(issued)) }
    }

    fn issued(&self, environment: &str) -> Result<String, Failure> {
        let portal = support::project::Portal::of_file(&self.send("GET", "/v1/platform", None, None)?.1, Path::new(&self.portal))?;
        let asked = json!({"environment": environment});
        let (_status, reply) = self.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        text(&reply, "wall")
    }

    /// The chain of `wall` in the live database signed by the sealer this test is, as the separate sealer signs it (design.md E5).
    fn seal(&self, wall: &str) -> Result<usize, Failure> {
        let wall: Uuid = id::parse(wall)?;
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
            let walls = Walls::connect(self.live.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer.seal_log(chain, &mut store).await? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }
}

/// The definitions file of one entity kind.
fn notes() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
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
    fn made() -> Result<Self, Failure> {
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
        std::fs::write(&file, notes())?;
        Ok(Self { server, key, project, sandbox, file })
    }

    /// `jowgik deploy` of the file to `to` on the sandbox wall.
    fn deploy(&self, to: &str) -> Result<Ran, Failure> {
        jowgik(&["deploy", "--key", &self.key, "--file", &self.file, "--to", to, "--front", &self.server.url(), "--project", &self.project, "--wall", &self.sandbox])
    }
}

/// The deploy declares in the project and then waits for the sealer; once the project's chain is signed, run again, it moves the wall and
/// reports done; run a third time it has nothing to apply.
#[test]
fn correct_a_deploy_by_the_command_declares_waits_for_the_sealer_then_moves_the_wall() -> Result<(), Failure> {
    let product = Product::made()?;
    let first = product.deploy("sandbox")?.json()?;
    let applied = |reply: &Value| reply.get("applied").and_then(Value::as_array).map(Vec::len);
    if first.get("done") != Some(&json!(false)) || applied(&first) != Some(3) || first.get("sealing") != Some(&json!(["Note"])) {
        return Err(Failure::unequal("the acts applied and the kind waiting for the sealer", &(3, "Note"), &first));
    }
    let _signed = product.server.seal(&product.project)?;
    let second = product.deploy("sandbox")?.json()?;
    if second.get("done") != Some(&json!(true)) || applied(&second) != Some(1) {
        return Err(Failure::unequal("the move applied, and done", &(1, true), &second));
    }
    let third = product.deploy("sandbox")?.json()?;
    if third.get("done") == Some(&json!(true)) && applied(&third) == Some(0) { Ok(()) } else { Err(Failure::unequal("nothing applied, and done", &(0, true), &third)) }
}

/// An environment that is neither sandbox nor production is refused `TargetUnknown` (JG1533), and a file the command cannot read `DefinitionsUnread`.
#[test]
fn correct_an_unknown_environment_and_an_unread_file_are_refused() -> Result<(), Failure> {
    let product = Product::made()?;
    product.deploy("staging")?.failed("JG1533", "an environment of no name the front knows")?;
    let missing = product.server.folder.file("none.json")?;
    jowgik(&["deploy", "--key", &product.key, "--file", &missing, "--to", "sandbox", "--front", &product.server.url(), "--project", &product.project, "--wall", &product.sandbox])?.failed("JG1610", "a file that is not there")
}

/// `found-under` before the sealer signed the project's chain is refused by the front with its code, JG1531, and founds nothing.
#[test]
fn correct_found_under_before_the_project_is_sealed_is_refused() -> Result<(), Failure> {
    let server = Server::start()?;
    let key = server.folder.file("dev.key")?;
    let _made = jowgik(&["keys", "new", "--out", &key])?.json()?;
    let project = server.issued("live")?;
    server.founded(&project, &jowgik(&["found", "--key", &key, "--wall", &project])?.json()?)?;
    let sandbox = server.issued("sandbox")?;
    jowgik(&["found-under", "--key", &key, "--wall", &sandbox, "--project", &project, "--front", &server.url()])?.failed("JG1609", "a project whose chain no sealer has signed")
}
