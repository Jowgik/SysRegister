//! The scene every attack stands on, made once (SSOT): an engine on a database of its own, a project wall that declares the kinds of
//! a small business (a stock that may not owe, a fund that may owe and hold, a team node kind with count rules), and two business
//! walls, A and B, each founded under that project and moved to every kind by its own sealed move act (design.md 4.7). The attacker is
//! a developer with a valid key: every call goes through the engine's one typed door (`Writer::apply`) and its typed readers
//! (`Walls::select`, `Walls::count`); no row is written by hand and no hook of the engine is bypassed. The scene follows the first red team's (branch
//! `redteam/fixture`, `tests/fixture/tests/redteam/scene.rs`), made again for this test binary because no existing test file may
//! change (founder, 2026-11-25: "copy for red team is ok"). The database is made by the fixture's one setup (`fixture::lane::fresh`).

use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Founding, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::judge::Declared as Leg;
use engine::outcome::{Applied, Outcome, Refused};
use engine::read::Read;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use node::fact::Ask;
use node::link::Beginning;
use record::fact::Stance;
use record::path::Move;
use record::start::Under;
use record::value::{Permit, Sides};
use seal::publish::Publication;
use std::future::Future;
use std::sync::Arc;
use store::stored::Reads;
use support::project::sealer_of;
use trigger::claim::{Custom, Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Body, Shelf, Version};

/// The name of the kind of the first agent of every wall.
const AGENT: &str = "Agent";

/// A failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// Runs `future` on a runtime of `workers` threads.
///
/// # Errors
/// The runtime could not be built, shown; the future's own error.
pub(crate) fn run<T>(workers: usize, future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(workers).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// What came of an act, as a check prints it beside what it wants.
pub(crate) fn said(got: &Result<Outcome, Refusal>) -> String {
    match got {
        Ok(Outcome::Applied(done)) => format!("Applied (transaction {})", done.transaction()),
        Ok(Outcome::Refused(done)) => format!("Refused({:?}, {})", done.cause(), done.cause().code()),
        Ok(Outcome::Repeated(done)) => format!("Repeated({:?}, {})", done.cause(), done.cause().code()),
        Ok(Outcome::Unproven(refusal)) => format!("Unproven({refusal:?}, {})", refusal.code()),
        Err(refusal) => format!("Err({refusal:?})"),
    }
}

/// The outcome must be an applied command.
pub(crate) fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<Applied, String> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done),
        other => Err(format!("{what}: want Applied, got {}", said(&other))),
    }
}

/// The outcome must be a refusal recorded with exactly the code `code`: in full, or, when the agent's last act was refused by the
/// same cause, by its repeat row (Decided 2026-11-14b, A and B). The refusal is given back, when there is one in full, for the
/// checks that read it further.
pub(crate) fn held(got: Result<Outcome, Refusal>, code: &str, what: &str) -> Result<Option<Refused>, String> {
    match got {
        Ok(Outcome::Refused(done)) if done.cause().code() == code => Ok(Some(done)),
        Ok(Outcome::Repeated(done)) if done.cause().code() == code => Ok(None),
        other => Err(format!("{what}: want a refusal with {code}, got {}", said(&other))),
    }
}

/// The outcome must be a refusal recorded with exactly the code `code`, and the caller keeps nothing of it.
pub(crate) fn refused(got: Result<Outcome, Refusal>, code: &str, what: &str) -> Result<(), String> {
    held(got, code, what).map(|_refusal| ())
}

/// The outcome must be a recorded refusal, of any cause; its code is given back and printed, so the log names what the engine said.
pub(crate) fn refusal_code(got: &Result<Outcome, Refusal>, what: &str) -> Result<&'static str, String> {
    match got {
        Ok(Outcome::Refused(done)) => Ok(done.cause().code()),
        Ok(Outcome::Repeated(done)) => Ok(done.cause().code()),
        other => Err(format!("{what}: want a recorded refusal, got {}", said(other))),
    }
}

/// Every command of `commands` sent to the wall's writer at once, behind a barrier, each from a task of its own.
pub(crate) async fn raced(wall: &Wall, commands: Vec<Command>) -> Result<Vec<Result<Outcome, Refusal>>, String> {
    let gate = Arc::new(tokio::sync::Barrier::new(commands.len()));
    let handles: Vec<tokio::task::JoinHandle<Result<Outcome, Refusal>>> = commands
        .into_iter()
        .map(|command| {
            let (gate, writer) = (Arc::clone(&gate), wall.writer.clone());
            tokio::spawn(async move {
                let _turn = gate.wait().await;
                writer.apply(command).await
            })
        })
        .collect();
    let mut answers = Vec::new();
    for handle in handles {
        answers.push(handle.await.map_err(shown)?);
    }
    Ok(answers)
}

/// The codes of the recorded refusals among `answers`, in their order: an applied act has none.
pub(crate) fn refusal_codes(answers: &[Result<Outcome, Refusal>]) -> Vec<&'static str> {
    let mut codes = Vec::new();
    for answer in answers {
        match answer {
            Ok(Outcome::Refused(done)) => codes.push(done.cause().code()),
            Ok(Outcome::Repeated(done)) => codes.push(done.cause().code()),
            Ok(Outcome::Applied(_) | Outcome::Unproven(_)) | Err(_) => {}
        }
    }
    codes
}

/// How many of `answers` are applied acts.
pub(crate) fn applied_count(answers: &[Result<Outcome, Refusal>]) -> usize {
    answers.iter().filter(|answer| matches!(answer, Ok(Outcome::Applied(_)))).count()
}

/// Every row of one unit's table the wall of `by` holds, read through the engine's typed reader.
pub(crate) async fn rows<S: Reads>(walls: &Walls, by: &Writer) -> Result<Vec<S>, String>
where
    Refusal: From<S::Refusal>,
{
    walls.select::<S>(by, &Read::<S>::of().map_err(shown)?).await.map_err(shown)
}

/// The attributes the kinds state: the state of every kind, a name, a count and a label of a node.
#[derive(Debug, Clone)]
pub(crate) struct Attrs {
    pub(crate) state: Uuid,
    pub(crate) name: Uuid,
    pub(crate) count: Uuid,
    pub(crate) label: Uuid,
    /// The measure the stock and the fund hold value in.
    pub(crate) measure: Uuid,
    /// A measure the wall declares and the stock does not.
    pub(crate) other_measure: Uuid,
}

impl Attrs {
    fn issued() -> Self {
        Self { state: id::issue(), name: id::issue(), count: id::issue(), label: id::issue(), measure: id::issue(), other_measure: id::issue() }
    }

    /// The attributes beside the state, each with its limits: what a wall declares beside its founding act's state.
    pub(crate) fn limited(&self) -> [(Uuid, StatedLimits); 3] {
        [
            (self.name, StatedLimits::text(0, 1_048_576, engine::declaration::format::every())),
            (self.count, StatedLimits::number(0, 1000)),
            (self.label, StatedLimits::text(0, 64, engine::declaration::format::every())),
        ]
    }

    /// The declaration of every attribute the kinds name, the state first: what a carried version is covered by.
    pub(crate) fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        let state = (self.state, StatedLimits::text(0, 1_048_576, engine::declaration::format::every()));
        std::iter::once(state).chain(self.limited()).map(|(attribute, limits)| FactDeclaration::parse(&attribute.to_string(), &limits).map_err(shown)).collect()
    }

    /// The fact that states `state`.
    pub(crate) fn stated(&self, state: &str) -> Result<FactAsk, String> {
        Ok(FactAsk::new(self.state, FactValue::text(state).map_err(shown)?, Stance::Assert))
    }
}

/// The two versions of a kind, as the project declared them.
pub(crate) fn pair<B>(chain: Vec<Kept<B>>) -> Result<(Kept<B>, Kept<B>), String> {
    let mut each = chain.into_iter();
    let (Some(first), Some(second)) = (each.next(), each.next()) else {
        return Err(String::from("a kind of two versions was declared with fewer"));
    };
    Ok((first, second))
}

/// A kind version and the project's sealed act that declared it, which a wall's move to it carries.
#[derive(Debug, Clone)]
pub(crate) struct Kept<B> {
    pub(crate) version: Version<B>,
    pub(crate) sealed: Declaring,
}

/// The kinds the project declared.
#[derive(Debug, Clone)]
pub(crate) struct Kinds {
    /// Draft, then open, then closed, each step named; may hold value and may not owe.
    pub(crate) stock: Kept<Entity>,
    /// May owe and hold, in the measure and in the other measure.
    pub(crate) fund: Kept<Entity>,
    /// The node kind: an open node holds at most two draft members.
    pub(crate) team: Kept<Membership>,
}

fn agent_kind(project: Uuid, state: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    let body = unit::agent::Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
    Ok(Shelf::<unit::agent::Agent>::of(project).declared(AGENT, body).map_err(shown)?.1)
}

/// A wall on the engine: its id, its origin's key, its first agent and the writer that takes its commands.
pub(crate) struct Wall {
    pub(crate) id: Uuid,
    pub(crate) origin: Uuid,
    pub(crate) key_id: Uuid,
    secret: Vec<u8>,
    pub(crate) agent: Uuid,
    action: Uuid,
    pub(crate) writer: Writer,
    /// The transaction of the founding act.
    pub(crate) founding: Uuid,
    pub(crate) project: Uuid,
    attrs: Attrs,
}

impl std::fmt::Debug for Wall {
    /// The ids of the wall, never the secret its acts are signed with.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Wall").field("id", &self.id).field("project", &self.project).finish_non_exhaustive()
    }
}

fn signed(key: OriginKey, wall: Uuid, agent: Uuid, action: Uuid, custom: Custom) -> Result<Signer, String> {
    let trigger = id::issue();
    let named = |name: Named| match name {
        Named::Wall => wall,
        Named::Id => trigger,
        Named::Agent => agent,
        Named::Action => action,
    };
    Signer::new(key, named, custom).map_err(shown)
}

impl Wall {
    /// A wall founded on `walls`: its founding act starts its first agent under the Agent kind and grants it every operation. A wall
    /// with no `under` is a project and declares the Agent kind itself; one with `under` moves to the kind as the project declared it,
    /// carrying the project's founding act sealed (design.md 4.7).
    async fn found(walls: &Walls, attrs: Attrs, under: Option<&Self>) -> Result<Self, String> {
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        let wall = foundation.wall();
        let project = match under {
            None => wall,
            Some(held) => held.id,
        };
        let first = Starting::of_version(&agent_kind(project, attrs.state)?).map_err(shown)?;
        let secret: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let (origin, action, key_id) = (id::issue(), id::issue(), id::issue());
        let agent = first.unit();
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key_id, KeyNamed::Agent => agent }, &secret).map_err(shown)?;
        let public = key.public();
        let state = FactDeclaration::parse(&attrs.state.to_string(), &StatedLimits::text(0, 1_048_576, engine::declaration::format::every())).map_err(shown)?;
        let carried = match under {
            None => Carried::declared(wall, &agent_kind(wall, attrs.state)?, [&state]),
            Some(held) => {
                let declaring = support::declared_by(walls, &held.writer, held.founding, &sealer_of(held.id)).await?;
                Carried::moved(held.id, &agent_kind(held.id, attrs.state)?, declaring, [&state])
            }
        }
        .map_err(shown)?;
        let mut founding = Founding::new(signed(key, wall, agent, action, Custom::Key(format!("key-{}", id::issue())))?, String::from("founds the wall"), first, &carried).map_err(shown)?;
        founding = founding.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let (writer, outcome) = walls.found(foundation, public, Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
        let done = applied(Ok(outcome), "the founding act")?;
        Ok(Self { id: wall, origin, key_id, secret, agent, action, writer, founding: done.transaction(), project, attrs })
    }

    /// The origin's own private key.
    pub(crate) fn key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key_id, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    /// The signer of this wall's origin for a trigger of its own, with a custom key of its own.
    pub(crate) fn signer(&self) -> Result<Signer, String> {
        signed(self.key()?, self.id, self.agent, self.action, Custom::Key(format!("key-{}", id::issue())))
    }

    /// A command of `reason` with no path and no start yet, under a custom key of its own.
    pub(crate) fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)
    }

    /// A command of `reason` that moves `moves`, under a custom key of its own.
    pub(crate) fn moving(&self, reason: &str, moves: Vec<Move>) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), moves).map_err(shown)
    }

    /// `command` must be applied.
    pub(crate) async fn applies(&self, command: Command, what: &str) -> Result<Applied, String> {
        applied(self.writer.apply(command).await, what)
    }

    /// `command` must be applied, and the caller keeps nothing of it.
    pub(crate) async fn does(&self, command: Command, what: &str) -> Result<(), String> {
        self.applies(command, what).await.map(|_done| ())
    }

    /// `command` must be refused with the code `code`.
    pub(crate) async fn refuses(&self, command: Command, code: &str, what: &str) -> Result<(), String> {
        held(self.writer.apply(command).await, code, what).map(|_refused| ())
    }

    /// The wall declares each of `facts` and each of `measures`, in one act that declares and does nothing else.
    async fn declare(&self, facts: &[(Uuid, StatedLimits)], measures: &[Uuid]) -> Result<(), String> {
        let mut declaring = DeclaringCommand::new(self.signer()?, String::from("declares what the kinds name")).map_err(shown)?;
        for (attribute, limits) in facts {
            declaring = declaring.declaring(Declare::Fact(FactDeclaration::parse(&attribute.to_string(), limits).map_err(shown)?));
        }
        for measure in measures {
            declaring = declaring.declaring(Declare::Measure(id::parse(&measure.to_string()).map_err(shown)?));
        }
        applied(self.writer.apply(declaring).await, "the declarations").map(|_done| ())
    }

    /// The act in which this wall carries `carried`: the project's act that declares a version, or the wall's own move to it.
    fn carries(&self, carried: &Carried, reason: &str) -> Result<Command, String> {
        let mut command = self.command(reason)?;
        for fact in carried.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The act in which the wall moves to the kind version `kept` as the project declared it.
    pub(crate) fn moves_to<B: Body>(&self, kept: &Kept<B>) -> Result<Command, String> {
        let carried = Carried::moved(self.project, &kept.version, kept.sealed.clone(), &self.attrs.covers()?).map_err(shown)?;
        self.carries(&carried, "moves to a kind version")
    }

    /// The act in which this wall moves to the kind version `kept`, as `project`, another project than its own, declared it.
    pub(crate) fn moves_across<B: Body>(&self, project: &Self, kept: &Kept<B>) -> Result<Command, String> {
        let carried = Carried::moved(project.id, &kept.version, kept.sealed.clone(), &self.attrs.covers()?).map_err(shown)?;
        self.carries(&carried, "moves to a kind version of another project")
    }

    /// The version `kept` this wall moves to, as the writer's own read of what the move would break takes it.
    pub(crate) fn carried_move<B: Body>(&self, kept: &Kept<B>) -> Result<Carried, String> {
        Carried::moved(self.project, &kept.version, kept.sealed.clone(), &self.attrs.covers()?).map_err(shown)
    }

    /// The act in which this wall, as a project, declares `version`.
    fn declares_version<B: Body>(&self, version: &Version<B>) -> Result<Command, String> {
        let carried = Carried::declared(self.id, version, &self.attrs.covers()?).map_err(shown)?;
        self.carries(&carried, "declares a kind version")
    }
}

/// The engine, the project, the kinds and two business walls that moved to every kind.
#[derive(Debug)]
pub(crate) struct Rig {
    pub(crate) walls: Walls,
    pub(crate) keys: Arc<dyn engine::keys::KeyService>,
    /// The database the engine is on, for a second engine that opens a wall again.
    pub(crate) url: String,
    pub(crate) project: Wall,
    pub(crate) attrs: Attrs,
    pub(crate) kinds: Kinds,
    pub(crate) a: Wall,
    pub(crate) b: Wall,
}

impl Rig {
    /// The scene, every act of it through the engine's typed door.
    pub(crate) async fn open() -> Result<Self, String> {
        let (walls, url, keys) = fixture::lane::fresh(16).await?;
        let attrs = Attrs::issued();
        let project = Wall::found(&walls, attrs.clone(),None).await?;
        project.declare(&attrs.limited(), &[]).await?;
        let stock = Self::declare_chain(&walls, &project, "stock", vec![Self::stock_body(&attrs)?]).await?;
        let fund = Self::declare_chain(&walls, &project, "fund", vec![Self::fund_body(&attrs)?]).await?;
        let team = Self::declare_chain(&walls, &project, "team", vec![Self::team_body(&attrs, 2)?]).await?;
        let kinds = Kinds { stock: Self::first_of(stock)?, fund: Self::first_of(fund)?, team: Self::first_of(team)? };
        let a = Self::business(&walls, attrs.clone(),&project, &kinds).await?;
        let b = Self::business(&walls, attrs.clone(),&project, &kinds).await?;
        Ok(Self { walls, keys, url, project, attrs, kinds, a, b })
    }

    /// The first of the versions a kind was declared with.
    pub(crate) fn first_of<B>(mut chain: Vec<Kept<B>>) -> Result<Kept<B>, String> {
        if chain.is_empty() { Err(String::from("a kind declared with no version")) } else { Ok(chain.remove(0)) }
    }

    /// The state a unit stands in now, as its current facts say.
    pub(crate) async fn state_of(&self, wall: &Wall, unit: Uuid) -> Result<String, String> {
        let facts = self.walls.current_facts(&wall.writer, unit).await.map_err(shown)?;
        let row = facts
            .iter()
            .find(|row| row.attribute() == self.attrs.state && matches!(row.stance(), Stance::Assert))
            .ok_or_else(|| format!("the unit {unit} states no state"))?;
        row.value().text_or(format!("the state of {unit} is no text")).map(str::to_owned)
    }

    /// How many members the node `node` of `wall` holds now, from the last membership row of each member the wall holds.
    pub(crate) async fn members_of(&self, wall: &Wall, node: Uuid) -> Result<usize, String> {
        let changes: Vec<node::change::Change<base::mark::Read>> = rows(&self.walls, &wall.writer).await?;
        let roster = node::roster::Roster::from_latest(wall.id, &changes).map_err(shown)?;
        Ok(match roster.members(node) {
            node::roster::Joined::Ever(members) => members.len(),
            node::roster::Joined::Never => 0,
        })
    }

    /// The move of `minor` of the measure from the unit `from`, of the kind `from_kind`, to the unit `to`, of the kind `to_kind`.
    pub(crate) fn legs(&self, from: (Uuid, &Kept<Entity>), to: (Uuid, &Kept<Entity>), minor: i64) -> Result<Move, String> {
        Leg::between(self.attrs.measure, from.0, &from.1.version, to.0, &to.1.version).map_err(shown)?.moving(minor).map_err(shown)
    }

    /// The versions 1, 2, 3 and so on of the kind `name` with `bodies`, each declared by the project's own act in order and sealed.
    async fn declare_chain<B: Body>(walls: &Walls, project: &Wall, name: &str, bodies: Vec<B>) -> Result<Vec<Kept<B>>, String> {
        let sealing = sealer_of(project.id);
        let mut shelf = Shelf::<B>::of(project.id);
        let mut chain = Vec::new();
        for body in bodies {
            let (next, version) = shelf.declared(name, body).map_err(shown)?;
            shelf = next;
            let made = project.applies(project.declares_version(&version)?, "the project declares a kind version").await?;
            let sealed = support::declared_by(walls, &project.writer, made.transaction(), &sealing).await?;
            chain.push(Kept { version, sealed });
        }
        Ok(chain)
    }

    /// The versions of the kind `name` with `bodies`, declared in the project after the scene stands: what an attack that moves a wall
    /// to a kind of its own needs.
    pub(crate) async fn declares<B: Body>(&self, name: &str, bodies: Vec<B>) -> Result<Vec<Kept<B>>, String> {
        Self::declare_chain(&self.walls, &self.project, name, bodies).await
    }

    /// A second project wall on the same engine, with the attributes the kinds name declared: another product's definitions.
    pub(crate) async fn another_project(&self) -> Result<Wall, String> {
        let project = Wall::found(&self.walls, self.attrs.clone(),None).await?;
        project.declare(&self.attrs.limited(), &[]).await?;
        Ok(project)
    }

    /// The versions of the kind `name` with `bodies`, declared in `project`, a project wall of this engine.
    pub(crate) async fn declares_in<B: Body>(&self, project: &Wall, name: &str, bodies: Vec<B>) -> Result<Vec<Kept<B>>, String> {
        Self::declare_chain(&self.walls, project, name, bodies).await
    }

    /// A business wall founded under `project`, which has declared what the kinds state and hold and has moved to no kind yet.
    pub(crate) async fn under(&self, project: &Wall) -> Result<Wall, String> {
        let wall = Wall::found(&self.walls, self.attrs.clone(),Some(project)).await?;
        wall.declare(&self.attrs.limited(), &[self.attrs.measure, self.attrs.other_measure]).await?;
        Ok(wall)
    }

    /// The seal of `wall` verified against the rows it holds, as the engine's own audit reads them: no row changed, removed, added or
    /// left unsealed, no gap in the chain.
    pub(crate) async fn audit(&self, wall: &Wall) -> Result<(), String> {
        let report = self.walls.verify(&wall.writer, &Publication::Nothing).await.map_err(shown)?;
        if report.findings().is_empty() { Ok(()) } else { Err(format!("the audit of wall {} names {} findings: {:?}", wall.id, report.findings().len(), report.findings())) }
    }

    /// The stock kind's body: draft, then open, then closed; a name and a count; value in the measure, never owing.
    pub(crate) fn stock_body(attrs: &Attrs) -> Result<Entity, String> {
        Entity::new(attrs.state, "draft", Sensitivity::NotSensitive, Access::Open)
            .and_then(|body| body.with(attrs.name, Sensitivity::NotSensitive))
            .and_then(|body| body.with(attrs.count, Sensitivity::NotSensitive))
            .and_then(|body| body.then("draft", "open"))
            .and_then(|body| body.then("open", "closed"))
            .map(|body| body.valued(Sides::declare(Permit::Refused, Permit::Allowed)))
            .and_then(|body| body.measuring(attrs.measure))
            .map_err(shown)
    }

    /// The fund kind's body: it may owe and hold, in the measure and in the other measure.
    pub(crate) fn fund_body(attrs: &Attrs) -> Result<Entity, String> {
        Entity::new(attrs.state, "active", Sensitivity::NotSensitive, Access::Open)
            .and_then(|body| body.with(attrs.name, Sensitivity::NotSensitive))
            .map(|body| body.valued(Sides::declare(Permit::Allowed, Permit::Allowed)))
            .and_then(|body| body.measuring(attrs.measure))
            .and_then(|body| body.measuring(attrs.other_measure))
            .map_err(shown)
    }

    /// The team node kind: an open node holds at most `most` draft members, and a draft member is in at most two open nodes.
    pub(crate) fn team_body(attrs: &Attrs, most: usize) -> Result<Membership, String> {
        let mut stating = Membership::stating(attrs.state, Sensitivity::NotSensitive, Access::Open, &["open", "closed"], &["draft", "open", "closed"], Direction::Flat)
            .and_then(|stating| stating.fact(attrs.label, Sensitivity::NotSensitive))
            .map_err(shown)?;
        for node in ["open", "closed"] {
            for member in ["draft", "open", "closed"] {
                let (per_node, per_member) = if node == "open" && member == "draft" { (Count::at_most(most), Count::at_most(2)) } else { (Count::any(), Count::any()) };
                stating = stating.rule(node, member, per_node, per_member).map_err(shown)?;
            }
        }
        stating.declared().map_err(shown)
    }

    /// A business wall under the project: it declares what the kinds state and hold and moves to every kind.
    async fn business(walls: &Walls, attrs: Attrs, project: &Wall, kinds: &Kinds) -> Result<Wall, String> {
        let wall = Wall::found(walls, attrs.clone(), Some(project)).await?;
        wall.declare(&attrs.limited(), &[attrs.measure, attrs.other_measure]).await?;
        wall.does(wall.moves_to(&kinds.stock)?, "the wall moves to the stock").await?;
        wall.does(wall.moves_to(&kinds.fund)?, "the wall moves to the fund").await?;
        wall.does(wall.moves_to(&kinds.team)?, "the wall moves to the team").await?;
        Ok(wall)
    }

    /// A start of a stock in its first state stating a name and a count, not yet applied.
    pub(crate) fn stock(&self, name: &str, count: i64) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.kinds.stock.version)
            .map_err(shown)?
            .stating(self.attrs.stated("draft")?)
            .stating(FactAsk::new(self.attrs.name, FactValue::text(name).map_err(shown)?, Stance::Assert))
            .stating(FactAsk::new(self.attrs.count, FactValue::number(count), Stance::Assert)))
    }

    /// A start of a fund, which may owe and hold.
    pub(crate) fn fund(&self) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.kinds.fund.version).map_err(shown)?.stating(self.attrs.stated("active")?))
    }

    /// The act that moves the unit `unit` to `state`.
    pub(crate) fn steps(&self, wall: &Wall, unit: Uuid, state: &str) -> Result<Command, String> {
        Ok(wall.command("moves a unit")?.changing(Changing::new(unit).stating(self.attrs.stated(state)?)))
    }

    /// The act that begins a node of the membership kind `kind` on `wall` in `state`, `members` its first members, and the node it
    /// begins.
    pub(crate) fn begins(&self, wall: &Wall, kind: &Kept<Membership>, members: &[&Starting], state: &str) -> Result<(Command, Beginning), String> {
        let command = wall.command("begins a node")?;
        let (first, others) = members.split_first().ok_or_else(|| String::from("a node is begun by its first member"))?;
        let under = Under::of(kind.version.name(), kind.version.version()).map_err(shown)?;
        let mut node = Beginning::by(wall.id, command.transaction(), 0, *first, under).map_err(shown)?;
        for other in others {
            node = node.with(*other);
        }
        node = node.stating(Ask::Fact { attribute: self.attrs.state, value: FactValue::text(state).map_err(shown)? });
        Ok((command.beginning(node.clone()), node))
    }

    /// The sum of every holding row of the wall in the measure: what each measure of a wall must come to, which is nothing.
    pub(crate) async fn held_in_all(&self, wall: &Wall) -> Result<i64, String> {
        let held: Vec<record::value::HoldingRow<base::mark::Read>> = rows(&self.walls, &wall.writer).await?;
        held.iter().filter(|line| line.measure() == self.attrs.measure).try_fold(0_i64, |sum, line| sum.checked_add(line.amount()).ok_or_else(|| String::from("a sum of holdings overflowed")))
    }

    /// How many units the wall holds.
    pub(crate) async fn units(&self, wall: &Wall) -> Result<usize, String> {
        Ok(rows::<record::start::Start<base::mark::Read>>(&self.walls, &wall.writer).await?.len())
    }

    /// How many transactions the wall holds.
    pub(crate) async fn transactions(&self, wall: &Wall) -> Result<usize, String> {
        Ok(rows::<transaction::Header<Cause, base::mark::Read>>(&self.walls, &wall.writer).await?.len())
    }
}
