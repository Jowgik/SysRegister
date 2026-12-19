//! The cost of an act on the kind path as the node count grows (design.md section 3: "Current members and count are keyed reads";
//! section 8: "Decisions read memory, never the database."). A wall holds a membership kind, a member kind and an operation kind
//! [Start, Join, State]; it is grown to 100, 1,000 and 10,000 nodes through the write path, one member in each, and at each size
//! three shapes of act are timed one by one on nodes of their own: a start that touches no node, a State of one node's fact, and a
//! call of the operation kind that starts a member, joins it to one node and states that node's fact. The time per act at each
//! size is printed (`--nocapture`); an act that does not apply fails the check. Bar 14, load, on the build box, not a cell-limit
//! run. No assert macro (clippy.toml): the check returns `Result<(), String>`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Founding, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use node::fact::Ask;
use node::link::Beginning;
use record::fact::Stance;
use record::start::Under;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::sync::Arc;
use std::time::Instant;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Operation, ParameterType, Bound};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Body, Shelf};

use fixture::carry::{Carrier as _, Project as _};

mod against_plain;

fn shown<E: std::fmt::Debug>(failure: E) -> String {
    format!("{failure:?}")
}

const AGENT: &str = "Agent";
const MEMBER: &str = "member";
const GROUP: &str = "group";
const CALL: &str = "call";
/// The node counts the wall is grown to, in order.
const SIZES: [usize; 3] = [100, 1_000, 10_000];
/// The nodes one growing act begins, each with a member of its own started by the act before it.
const PER_ACT: usize = 100;
/// The acts of each shape timed at each size.
const TIMED: usize = 20;

struct World {
    wall: Uuid,
    origin: Uuid,
    key: Uuid,
    secret: Vec<u8>,
    agent: Uuid,
    action: Uuid,
    state: Uuid,
    label: Uuid,
    /// The project that declares the kinds the wall moves to: the wall of definitions, with no business data (design.md 4.7).
    project: Uuid,
    /// The project's sealed act that declared the agent kind, which the founding act of a wall that is no project carries.
    declaring: Option<Declaring>,
}

/// The project's wall as the wall that moves to its kinds holds it: its world and its writer.
struct Project {
    world: World,
    writer: Writer,
}

impl World {
    fn new() -> Self {
        Self {
            wall: id::issue(),
            origin: id::issue(),
            key: id::issue(),
            secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect(),
            agent: id::issue(),
            action: id::issue(),
            state: base::id::issue(),
            label: base::id::issue(),
            project: id::issue(),
            declaring: None,
        }
    }

    fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    fn signer(&self) -> Result<Signer, String> {
        let trigger = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => trigger,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(format!("key-{trigger}"))).map_err(shown)
    }

    fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)
    }

    async fn carries<B: Body + Clone>(&self, walls: &Walls, project: &Project, name: &str, body: B) -> Result<Command, String> {
        self.carrying(walls, project, &self.version_of(name, body)?).await
    }

    /// The covers of the kinds: the state and the label.
    fn covers(&self) -> Result<[FactDeclaration; 2], String> {
        Ok([self.state_declared()?, FactDeclaration::parse(&self.label.to_string(), &StatedLimits::text(0, 1_048_576, engine::declaration::format::every())).map_err(shown)?])
    }

    fn declares(&self) -> Result<DeclaringCommand, String> {
        let any = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
        let label = FactDeclaration::parse(&self.label.to_string(), &any).map_err(shown)?;
        Ok(DeclaringCommand::new(self.signer()?, String::from("declares the label")).map_err(shown)?.declaring(Declare::Fact(label)))
    }

    /// The state attribute, a text, as the founding act declares it: the agent kind it founds the wall with names it.
    fn state_declared(&self) -> Result<FactDeclaration, String> {
        FactDeclaration::parse(&self.state.to_string(), &StatedLimits::text(0, 1_048_576, engine::declaration::format::every())).map_err(shown)
    }

    /// A member in its first state, not yet started.
    fn member(&self) -> Result<Starting, String> {
        let kind = Shelf::<Entity>::of(self.project).declared(MEMBER, member_kind(self)?).map_err(shown)?.1;
        Ok(Starting::of_version(&kind).map_err(shown)?.stating(FactAsk::new(self.state, FactValue::text("a").map_err(shown)?, Stance::Assert)))
    }

    /// The change that states `text` as the label of `node`.
    fn labelling(&self, node: Uuid, text: &str) -> Result<Changing, String> {
        Ok(Changing::node(node).stating(FactAsk::new(self.label, FactValue::text(text).map_err(shown)?, Stance::Assert)))
    }
}

impl fixture::carry::Project for World {
    fn project(&self) -> Uuid {
        self.project
    }
}

impl fixture::carry::Carrier for World {
    fn wall(&self) -> Uuid {
        self.wall
    }

    fn signed(&self, reason: &str) -> Result<Command, String> {
        self.command(reason)
    }

    fn standing(&self) -> Result<Vec<FactDeclaration>, String> {
        self.covers().map(Vec::from)
    }
}

impl fixture::carry::Projected for Project {
    type World = World;

    fn world(&self) -> &World {
        &self.world
    }

    fn writer(&self) -> &Writer {
        &self.writer
    }
}

impl fixture::held::Stating for World {
    fn stated_by(&self) -> Uuid {
        self.state
    }
}

/// The membership kind: nodes open, members a, every count any, a label.
fn group(world: &World) -> Result<Membership, String> {
    Membership::stating(world.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], Direction::Flat)
        .and_then(|stating| stating.fact(world.label, Sensitivity::NotSensitive))
        .and_then(|stating| stating.rule("open", "a", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)
}

/// The member kind, declared once for both its homes (the direct start and the carried version): its state, and the label it
/// describes, so a member may be started with its label.
fn member_kind(world: &World) -> Result<Entity, String> {
    Entity::new(world.state, "a", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|kind| kind.with(world.label, Sensitivity::NotSensitive))
        .map_err(shown)
}

/// The operation kind [Start, Join, State], its grant Start: it starts a member with the parameter `name` as its label, begins a node
/// with it in the state the parameter `opened` names, and states the parameter `name` as the label of the unit parameter `node`, an
/// existing node of the group kind.
fn call(world: &World) -> Result<Operation, String> {
    let steps = vec![
        Bound::start("unit", MEMBER, &[(world.label, "name")]).map_err(shown)?,
        Bound::join(GROUP, "unit", &[], &[(world.state, "opened")]).map_err(shown)?,
        Bound::state("node", &[(world.label, "name")]).map_err(shown)?,
    ];
    let parameters = [
        ("name", ParameterType::Fact(FactType::Text)),
        ("opened", ParameterType::Fact(FactType::Text)),
        ("node", ParameterType::Unit(String::from(GROUP))),
    ];
    Operation::declared(&parameters, Primitive::Start, steps, &[]).map_err(shown)
}

fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<(), String> {
    applied_by(got, what).map(|_transaction| ())
}

/// As `applied`, giving the transaction that applied the command.
fn applied_by(got: Result<Outcome, Refusal>, what: &str) -> Result<Uuid, String> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done.transaction()),
        Ok(Outcome::Refused(done)) => Err(format!("{what}: refused {:?} {}", done.cause(), done.cause().code())),
        Ok(Outcome::Repeated(done)) => Err(format!("{what}: repeated {:?}", done.cause())),
        Ok(Outcome::Unproven(refusal)) => Err(format!("{what}: unproven {refusal:?}")),
        Err(refusal) => Err(format!("{what}: error {refusal:?}")),
    }
}

async fn engine_on() -> Result<Walls, String> {
    let named = std::env::var("DATABASE_URL").map_err(shown)?;
    let (server, _database) = named.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/{}", format!("speed_{}", id::issue()).replace('-', ""));
    Postgres::create_database(&url).await.map_err(shown)?;
    let service: Arc<dyn engine::keys::KeyService> = engine::keys::empty();
    // The key only: this sealer never signs, so any wall does.
    let sealed = sealer(Uuid::nil()).key();
    let anchor = engine::walls::Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(sealed)), sealed);
    let walls = Walls::connect(&url, 16, service, anchor).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok(walls)
}

/// The sealer whose key every wall of this test is anchored to, and which signs the heads of the blocks a move carries
/// (`support::declared_by`).
fn sealer(wall: Uuid) -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// The wall of `world` founded, as a project or as a wall that moves to its project's kinds: its writer, and the transaction of its first act.
async fn founded_wall(walls: &Walls, world: &mut World, projecting: bool) -> Result<(Writer, Uuid), String> {
    let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
    world.wall = foundation.wall();
    if projecting {
        world.project = world.wall;
    }
    let agent_kind = Shelf::<unit::agent::Agent>::of(world.project).declared(AGENT, unit::agent::Agent::new(world.state, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?).map_err(shown)?.1;
    let first = Starting::of_version(&agent_kind).map_err(shown)?;
    world.agent = first.unit();
    let state = world.state_declared()?;
    let covers = [&state];
    let carried = match (&world.declaring, projecting) {
        (None, true) => Carried::declared(world.project, &agent_kind, covers).map_err(shown)?,
        (Some(declaring), false) => Carried::moved(world.project, &agent_kind, declaring.clone(), covers).map_err(shown)?,
        _ => return Err(String::from("a wall founds as a project with no declaring act, or as another wall with the project's")),
    };
    let mut founding = Founding::new(world.signer()?, String::from("founds the wall"), first, &carried).map_err(shown)?.declaring(state);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let (writer, outcome) = walls.found(foundation, world.origin_key()?.public(), Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
    let transaction = applied_by(Ok(outcome), "the founding act")?;
    Ok((writer, transaction))
}

/// A wall founded in a project founded first (a wall of its own whose founding act declares the agent kind and which declares the label),
/// its attributes declared and the four kinds carried in.
async fn founded(walls: &Walls, world: &mut World) -> Result<(Writer, Project), String> {
    let mut project = World::new();
    project.state = world.state;
    project.label = world.label;
    let (pwriter, declared) = founded_wall(walls, &mut project, true).await?;
    applied(pwriter.apply(project.declares()?).await, "the project declares the label")?;
    world.project = project.wall;
    world.declaring = Some(support::declared_by(walls, &pwriter, declared, &sealer(pwriter.wall())).await?);
    let project = Project { world: project, writer: pwriter };
    let (writer, _first) = founded_wall(walls, world, false).await?;
    applied(writer.apply(world.declares()?).await, "the label is declared")?;
    applied(writer.apply(world.carries(walls, &project, MEMBER, member_kind(world)?).await?).await, "the member kind")?;
    applied(writer.apply(world.carries(walls, &project, GROUP, group(world)?).await?).await, "the membership kind")?;
    applied(writer.apply(world.carries(walls, &project, CALL, call(world)?).await?).await, "the operation kind")?;
    Ok((writer, project))
}

/// `PER_ACT` nodes more: one act starts their members, the next begins them, each with its member and in the state open.
async fn grown(writer: &Writer, world: &World, nodes: &mut Vec<Beginning>) -> Result<(), String> {
    let mut members = Vec::new();
    let mut starting = world.command("starts members")?;
    for _each in 0..PER_ACT {
        let member = world.member()?;
        starting = starting.starting(member.clone());
        members.push(member);
    }
    applied(writer.apply(starting).await, "the members are started")?;
    let mut beginning = world.command("begins nodes")?;
    for (position, member) in members.iter().enumerate() {
        let node = Beginning::by(writer.wall(), beginning.transaction(), position, member, Under::of(GROUP, 1).map_err(shown)?)
            .map_err(shown)?
            .stating(Ask::Fact { attribute: world.state, value: FactValue::text("open").map_err(shown)? });
        nodes.push(node.clone());
        beginning = beginning.beginning(node);
    }
    applied(writer.apply(beginning).await, "the nodes are begun")
}

/// The micros per act of `TIMED` acts, each made by `make` for one of `TIMED` nodes spread over `nodes`.
async fn timed(writer: &Writer, nodes: &[Beginning], what: &str, make: impl Fn(&Beginning) -> Result<Command, String>) -> Result<u128, String> {
    let step = nodes.len().checked_div(TIMED).ok_or_else(|| String::from("no step"))?;
    let mut chosen = Vec::new();
    for place in 0..TIMED {
        let at = place.checked_mul(step).ok_or_else(|| String::from("no place"))?;
        chosen.push(make(nodes.get(at).ok_or_else(|| format!("no node at {at}"))?)?);
    }
    let began = Instant::now();
    for command in chosen {
        applied(writer.apply(command).await, what)?;
    }
    began.elapsed().as_micros().checked_div(u128::from(u32::try_from(TIMED).map_err(shown)?)).ok_or_else(|| String::from("no division"))
}

#[test]
fn load_the_time_per_act_on_the_kind_path_as_the_node_count_grows() -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().map_err(shown)?;
    runtime.block_on(async {
        let walls = engine_on().await?;
        let mut world = World::new();
        let (writer, _project) = founded(&walls, &mut world).await?;
        let mut nodes: Vec<Beginning> = Vec::new();
        let mut table = Vec::new();
        for size in SIZES {
            let grow_began = Instant::now();
            while nodes.len() < size {
                grown(&writer, &world, &mut nodes).await?;
            }
            let grow = grow_began.elapsed().as_millis();
            let start = timed(&writer, &nodes, "a start", |_node| Ok(world.command("starts a member")?.starting(world.member()?))).await?;
            let state = timed(&writer, &nodes, "a node's State", |node| Ok(world.command("states a node's label")?.changing(world.labelling(node.id(), "state")?))).await?;
            let called = timed(&writer, &nodes, "a call of [Start, Join, State]", |node| {
                // The call is handed alone: the start, the join and the state are the steps of the operation kind, which the writer expands.
                world
                    .command("calls the operation kind")?
                    .calling_handing(CALL, 1, Primitive::Start, &[("name", FactValue::text("a name").map_err(shown)?), ("opened", FactValue::text("open").map_err(shown)?)], &[("node", node.id())])
                    .map_err(shown)
            })
            .await?;
            println!("load: nodes {size}: grown in {grow} ms; micros per act: start {start}, a node's State {state}, a call of [Start, Join, State] {called}");
            table.push((size, start, state, called));
        }
        println!("load: (nodes, start, a node's State, a call of [Start, Join, State]) micros per act, {TIMED} acts each: {table:?}");
        if table.len() == SIZES.len() { Ok(()) } else { Err(format!("{table:?}")) }
    })
}
