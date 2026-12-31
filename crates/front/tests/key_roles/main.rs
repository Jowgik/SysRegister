//! What a key's role opens at the front's door, over real HTTP (design.md section 8: "read (Read)", "deploy (Declare, End)"; design.md
//! 4.5: "An act needs the grant for every operation it calls: one grant for an operation called at a level, or the grant of each unit
//! primitive a mixed act calls, and no grant stands for another."): the deploy route calls Declare and a read route Read, so a
//! deploy-role key deploys and reads nothing, and a read-role key reads and deploys nothing. The harness is the keys tests' own file,
//! included once and not copied.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

#[path = "../keys/harness.rs"]
mod harness;
mod product;

use crate::harness::{Developer, Reply, Server, Where, now};
use crate::product::Product;
use base::id::{self, Uuid};
use contract::definitions::{Compiled, Definitions};
use contract::founding::Founder;
use contract::names::Names;
use contract::state::State;
use contract::wire::{Asked, Environment, ProofBody};
use engine::command::{Command, Starting};
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer, Target};
use support::failure::Failure;
use trigger::key::Role;

/// The code of an operation the acting key's role does not permit.
const NOT_IN_ROLE: &str = "JG1047";

/// The definitions file of one entity kind, a note with a status.
fn notes() -> String {
    json!({"kinds": [{
        "name": "Note",
        "atom": "entity",
        "access": "open",
        "state": "status",
        "first": "draft",
        "steps": [{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}],
        "facts": [{
            "name": "status",
            "sensitive": false,
            "required": true,
            "limits": {"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published"]}},
        }],
    }]})
    .to_string()
}

/// One call of the deploy route for the sandbox wall of `developer`, both proofs its one key's, carrying `acts`.
fn deploy(server: &Server, developer: &Developer, acts: &[(Uuid, Command)]) -> Result<Reply, Failure> {
    let (project, wall) = (developer.project.clone(), developer.wall()?);
    let proof = |at: &Where| developer.proof(at, Deploy::asked(at.wall, &Target::Sandbox)?, id::issue());
    let body = Deploy::request(&notes(), &Target::Sandbox, wall.wall, &proof(&project)?, &proof(&wall)?, acts)?;
    server.send("POST", &format!("/v1/walls/{}/deploy", project.wall), None, Some(&body))
}

/// The kinds of the wall `at`, read by `developer`'s key.
fn kinds(server: &Server, developer: &Developer, at: &Where) -> Result<Reply, Failure> {
    let proof = ProofBody::shown(&developer.proof(at, Asked::Kinds.hash(at.wall)?, id::issue())?);
    server.send("GET", &format!("/v1/walls/{}/kinds", at.wall), Some(&proof), None)
}

/// The names of the kinds a reply of the kinds route lists.
fn named(reply: &Reply) -> Result<Vec<&str>, Failure> {
    if reply.status != 200 {
        return Err(Failure::unequal("the status of the kinds read", &200, reply));
    }
    let listed = reply.body.get("kinds").and_then(Value::as_array).ok_or_else(|| Failure::missing("kinds", reply))?;
    listed.iter().map(|kind| kind.get("name").and_then(Value::as_str).ok_or_else(|| Failure::missing("name", kind))).collect()
}

/// A command signed by `developer` at `at` that starts a unit of the project's Agent kind: the operation Start, which neither role holds.
fn starts_a_unit(developer: &Developer, at: &Where) -> Result<Command, Failure> {
    let starting = Starting::of_version(&Founder::agent_kind(developer.project.wall)?)?.stating(State::Active.stated()?);
    Ok(Command::new(developer.signer(at)?, String::from("starts a unit"), Vec::new())?.starting(starting))
}

/// The key `developer` holds is a row of the sandbox wall that carries `role`: what each refusal below is told apart by.
fn holds_role(server: &Server, developer: &Developer, role: &Role) -> Result<(), Failure> {
    let wall = developer.wall()?.wall;
    let rows = server.rows(wall, &Environment::Sandbox)?;
    if !rows.begun.contains(&developer.key()) {
        return Err(Failure::missing("key among the keys begun on the sandbox wall", &developer.key()));
    }
    let held = rows.set.named(developer.key())?.meta().ok_or_else(|| Failure::missing("metadata of the key", &developer.key()))?;
    if held.role() == role { Ok(()) } else { Err(Failure::unequal("the role of the key", role, held.role())) }
}

/// A deploy-role key drives a whole deploy: the project declares the file's facts and kind, the sandbox wall moves to it, and nothing is
/// refused. A read-role key of the same product then lists the kind on both walls.
#[test]
fn correct_a_deploy_role_key_deploys_and_a_read_role_key_reads_what_it_deployed() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::with_roles(&server, &["deploy", "read"])?;
    let deployer = Developer::of(&server, made.secret("deploy")?)?;
    holds_role(&server, &deployer, &Role::Deploy)?;
    let project = deployer.project.wall;
    let compiled: Compiled = Definitions::parse(&notes())?.compile(&Names::of(project), &notes())?;
    let mut acts: Vec<(Uuid, Command)> = Vec::new();
    let mut applied = 0_usize;
    let mut done = false;
    for _round in 0_u8..8_u8 {
        let reply = deploy(&server, &deployer, &acts)?;
        if reply.status != 200 {
            return Err(Failure::unequal("the status of a deploy by a deploy-role key", &200, &reply));
        }
        let answer: DeployAnswer = serde_json::from_value(reply.body.clone()).map_err(|why| Failure::from(why).within(&reply))?;
        applied = applied.checked_add(answer.applied().len()).ok_or_else(|| Failure::overflow("the acts applied"))?;
        let _signed = server.seal(project, &Environment::Live)?;
        done = answer.done();
        if done {
            break;
        }
        acts = answer.signed(&compiled, |wall| {
            let at = if wall == project { Ok(deployer.project.clone()) } else { deployer.wall() };
            at.and_then(|held| deployer.signer(&held)).map_err(|_unsigned| contract::refusal::Refusal::StepUnknown)
        })?;
    }
    // The project's facts, its kind and the sandbox wall's facts, then the wall's move.
    if !done || applied != 4 {
        return Err(Failure::unequal("the end of the deploy and the acts it applied", &(true, 4_usize), &(done, applied)));
    }
    let reader = Developer::of(&server, made.secret("read")?)?;
    for at in [reader.project.clone(), reader.wall()?] {
        let listed = kinds(&server, &reader, &at)?;
        if !named(&listed)?.contains(&"Note") {
            return Err(Failure::missing("kind the deploy-role key deployed", &listed).within(&at.wall));
        }
    }
    Ok(())
}

/// A read-role key is refused at the deploy route by its role, before anything is applied: its Read does not stand for Declare. The same
/// key reads both walls.
#[test]
fn correct_a_read_role_key_reads_and_is_refused_at_the_deploy_route() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::with_roles(&server, &["read"])?;
    let reader = Developer::of(&server, made.secret("read")?)?;
    holds_role(&server, &reader, &Role::Read)?;
    deploy(&server, &reader, &[])?.refused(403, NOT_IN_ROLE, "a deploy by a read-role key")?;
    for at in [reader.project.clone(), reader.wall()?] {
        let listed = kinds(&server, &reader, &at)?;
        if named(&listed)?.contains(&"Note") {
            return Err(Failure::unequal("the kinds after a refused deploy", "no Note", &listed).within(&at.wall));
        }
    }
    Ok(())
}

/// A deploy-role key is refused at a read route by its role, on the project wall and on the sandbox wall: its Declare does not stand for
/// Read.
#[test]
fn correct_a_deploy_role_key_is_refused_at_a_read_route() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::with_roles(&server, &["deploy"])?;
    let deployer = Developer::of(&server, made.secret("deploy")?)?;
    holds_role(&server, &deployer, &Role::Deploy)?;
    for at in [deployer.project.clone(), deployer.wall()?] {
        kinds(&server, &deployer, &at)?.refused(403, NOT_IN_ROLE, "a read by a deploy-role key")?;
    }
    Ok(())
}

/// An act names what it calls in its command, so the front proves its key and the writer judges its role: a start by a read-role key is
/// the writer's recorded refusal, on the sandbox wall and on the live project wall with the portal's second factor, and a start by a
/// write-role key applies.
#[test]
fn correct_an_act_is_held_to_its_keys_role_by_the_writer() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::with_roles(&server, &["read", "write"])?;
    let reader = Developer::of(&server, made.secret("read")?)?;
    let on_sandbox = reader.wall()?;
    Developer::act(&server, &on_sandbox, &starts_a_unit(&reader, &on_sandbox)?)?.refused(409, NOT_IN_ROLE, "a start by a read-role key on the sandbox wall")?;
    let factor = server.factor(reader.project.wall, now()?)?;
    Developer::act_factored(&server, &reader.project, &starts_a_unit(&reader, &reader.project)?, &factor)?.refused(409, NOT_IN_ROLE, "a start by a read-role key on the project wall")?;
    let writer = Developer::of(&server, made.secret("write")?)?;
    let at = writer.wall()?;
    let _started = Developer::act(&server, &at, &starts_a_unit(&writer, &at)?)?.applied("a start by a write-role key")?;
    Ok(())
}
