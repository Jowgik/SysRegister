//! What the developer's key does once it is made: an act signed with it applies on its environment's wall, a key of one environment
//! reaches no wall of the other, and a deploy driven by it moves the walls.

use crate::harness::{Developer, Reply, Server, Where, shown};
use crate::product::Product;
use base::id::{self, Uuid};
use engine::command::{Command, Starting};
use contract::definitions::{Compiled, Definitions};
use serve::deploy::{Deploy, DeployAnswer, Target};
use contract::founding::Founder;
use contract::names::Names;
use contract::refusal::Refusal;
use contract::state::State;
use serde_json::{Value, json};
use trigger::claim::Signer;

/// The code the engine refuses a claim of a key the wall does not hold with.
const KEY_UNKNOWN: &str = "JG405";

/// A unit of the project's Agent kind started at `at`, signed by `developer`'s key: the act's reply. Every wall of a product carries the
/// project's Agent kind, so the one start serves the project wall and the walls under it.
fn started_unit(server: &Server, developer: &Developer, at: Where, project: Uuid) -> Result<Reply, String> {
    let starting = Starting::of_version(&Founder::agent_kind(project).map_err(shown)?).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
    let command = Command::new(developer.signer(at.clone())?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting);
    developer.act(server, at, &command)
}

/// The Sandbox key's act applies on the developer's sandbox wall and on the project wall, the Production key's on the live wall and on
/// the project wall; each key's place names the wall of its environment once it is founded.
#[test]
fn correct_an_act_signed_by_the_developers_key_applies_on_its_wall() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let (sandbox_wall, live_wall) = (made.sandbox(&server)?, made.live(&server)?);
    let sandbox = Developer::of(&server, &made.secret("sandbox")?)?;
    let production = Developer::of(&server, &made.secret("production")?)?;
    if sandbox.wall()?.wall != sandbox_wall || production.wall()?.wall != live_wall || sandbox.project.wall != made.project || production.project.wall != made.project {
        return Err(format!("want each key's place to name the project {} and its environment's wall", made.project));
    }
    for (what, developer) in [("the Sandbox key", &sandbox), ("the Production key", &production)] {
        let _on_project = started_unit(&server, developer, developer.project.clone(), made.project)?.applied(&format!("{what} on the project wall"))?;
        let _on_wall = started_unit(&server, developer, developer.wall()?, made.project)?.applied(&format!("{what} on its environment's wall"))?;
    }
    Ok(())
}

/// A key is a key of its environment's wall alone: the Sandbox key's claim at the live wall is refused as the key of no such wall.
#[test]
fn correct_a_sandbox_key_reaches_no_live_wall() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let _sandbox_wall = made.sandbox(&server)?;
    let _live_wall = made.live(&server)?;
    let sandbox = Developer::of(&server, &made.secret("sandbox")?)?;
    let production = Developer::of(&server, &made.secret("production")?)?;
    started_unit(&server, &sandbox, production.wall()?, made.project)?.refused(403, KEY_UNKNOWN, "the Sandbox key's act at the live wall")
}

/// The definitions file of one entity kind, a note with a status and a title.
fn notes() -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": only});
    json!({"kinds": [{
        "name": "Note",
        "atom": "entity",
        "access": "open",
        "state": "status",
        "first": "draft",
        "steps": [{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}],
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))},
            {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))},
        ],
    }]})
    .to_string()
}

/// One deploy of a file to the wall of `developer`'s environment, driven as `jowgik deploy` drives it: both claims are the one key's.
struct Deployer<'a> {
    server: &'a Server,
    developer: &'a Developer,
    target: Target,
}

impl Deployer<'_> {
    /// One call of the deploy route, carrying `acts`.
    fn call(&self, definitions: &str, acts: &[(Uuid, Command)]) -> Result<Reply, String> {
        let (project, wall) = (self.developer.project.clone(), self.developer.wall()?);
        let proof = |at: Where| self.developer.proof(at.clone(), Deploy::asked(at.wall, self.target.clone()).map_err(shown)?, id::issue());
        let body = Deploy::request(definitions, self.target.clone(), wall.wall, &proof(project.clone())?, &proof(wall.clone())?, acts).map_err(shown)?;
        self.server.send("POST", &format!("/v1/walls/{}/deploy", project.wall), None, Some(&body))
    }

    /// The signer of the wall `wall`, which is the project or the wall moved.
    fn signer_of(&self, wall: Uuid) -> Result<Signer, Refusal> {
        let at = if wall == self.developer.project.wall { Ok(self.developer.project.clone()) } else { self.developer.wall() };
        at.and_then(|held| self.developer.signer(held)).map_err(|_unsigned| Refusal::StepUnknown)
    }

    /// The deploy run until nothing is left to sign, the sealer signing the project's chain after each call: every answer in order.
    fn run(&self, definitions: &str) -> Result<Vec<DeployAnswer>, String> {
        let project = self.developer.project.wall;
        let compiled: Compiled = Definitions::parse(definitions).map_err(shown)?.compile(&Names::of(project), definitions).map_err(shown)?;
        let mut answers = Vec::new();
        let mut acts: Vec<(Uuid, Command)> = Vec::new();
        for _round in 0..8 {
            let reply = self.call(definitions, &acts)?;
            if reply.status != 200 && reply.status != 409 {
                return Err(format!("a deploy: want 200 or 409, got {reply:?}"));
            }
            let answer: DeployAnswer = serde_json::from_value(reply.body.clone()).map_err(|why| format!("a deploy's answer is not its type ({why}): {reply:?}"))?;
            let _signed = self.server.seal(project, contract::wire::Environment::Live)?;
            let finished = answer.done() || answer.refused().is_some();
            acts = if finished { Vec::new() } else { answer.signed(&compiled, |wall| self.signer_of(wall)).map_err(shown)? };
            answers.push(answer);
            if finished {
                return Ok(answers);
            }
        }
        Err(format!("the deploy did not finish in 8 calls: {answers:?}"))
    }

    /// The deploy run to its end with every act applied and nothing refused: how many acts it applied.
    fn finished(&self, definitions: &str) -> Result<usize, String> {
        let answers = self.run(definitions)?;
        let last = answers.last().ok_or_else(|| String::from("no answer"))?;
        if !last.done() || last.refused().is_some() || !last.next().is_empty() {
            return Err(format!("the deploy did not finish: {answers:?}"));
        }
        Ok(answers.iter().map(|answer| answer.applied().len()).sum())
    }
}

/// A deploy driven by the Sandbox key moves the sandbox wall to the file's kind, and one driven by the Production key moves the live
/// wall: the keys sign the project's claims and their own wall's, and every act applies.
#[test]
fn correct_a_deploy_driven_by_the_developers_key_applies() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let (_sandbox_wall, _live_wall) = (made.sandbox(&server)?, made.live(&server)?);
    let sandbox = Developer::of(&server, &made.secret("sandbox")?)?;
    let production = Developer::of(&server, &made.secret("production")?)?;
    // The project's facts, its kind and the sandbox wall's facts, then the wall's move.
    let first = Deployer { server: &server, developer: &sandbox, target: Target::Sandbox }.finished(&notes())?;
    if first != 4 {
        return Err(format!("want 4 acts applied for the sandbox, got {first}"));
    }
    // The project already holds the facts and the kind: the live wall's facts, then its move.
    let second = Deployer { server: &server, developer: &production, target: Target::Production }.finished(&notes())?;
    if second != 2 {
        return Err(format!("want 2 acts applied for the live wall, got {second}"));
    }
    Ok(())
}
