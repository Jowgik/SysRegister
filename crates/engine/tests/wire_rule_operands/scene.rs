//! The scene every check stands on: a project that declares the kinds (approval, credit, treasury, invoice, series; version 2 of
//! approval, credit and series has no rule) and a wall that moves to version 1 of each, a second agent (the checker) with State and
//! authority over a pool, and a treasury unit that owes. Every act applied after the founding is logged, so a replay applies it again.

use unit::records::Stateful;
use crate::common::{Lane, World, applied, denied, lane, ok, rows, shown};
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use record::start::Under;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::{Clock, Writer};
use node::link::Beginning;
use operators::rule::{Filter, Fold, Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use base::id as attribute;
use record::fact::Stance;
use record::path::Move;
use std::sync::{Arc, Mutex};
use trigger::key::{KeyNamed, OriginKey};
use unit::membership::{Count, Direction, Membership};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::shared::{number};
pub(crate) use fixture::carry::carry;


#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) state: Uuid,
    pub(crate) request: Uuid,
    pub(crate) approval: Uuid,
    pub(crate) limit: Uuid,
    pub(crate) number: Uuid,
    pub(crate) measure: Uuid,
}

impl Names {
    /// The proof that declarations stand for every fact attribute the fixture's kinds name, the ones the wall declares.
    fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        let declarations: Vec<FactDeclaration> = [self.state, self.request, self.approval, self.limit, self.number]
            .iter()
            .map(|attribute| FactDeclaration::parse(&attribute.to_string(), &World::any_text()).map_err(shown))
            .collect::<Result<_, _>>()?;
        Ok(declarations)
    }

    /// `version` as the project `defines` declares it, through the typed door.
    pub(crate) fn declared<B: unit::shelf::Body>(&self, defines: &fixture::ProjectWall, version: &Version<B>) -> Result<Carried, String> {
        defines.defines(version, &self.standing_declarations()?).map_err(shown)
    }

    /// `version` as a wall moves to it, through the typed door, carrying the project's declaring act `sealed`.
    pub(crate) fn moved<B: unit::shelf::Body>(&self, project: Uuid, version: &Version<B>, sealed: Declaring) -> Result<Carried, String> {
        engine::kind_rules::carried::Carried::moved(project, version, sealed, &self.standing_declarations()?).map_err(shown)
    }

    /// The project's wall `pwriter` declares `version` by `project`'s act, and the act as the wall sealed it.
    pub(crate) async fn sealed<B: unit::shelf::Body>(&self, lane: &Lane, project: &World, pwriter: &Writer, defines: &fixture::ProjectWall, version: &Version<B>, what: &str) -> Result<Declaring, String> {
        let act = applied(pwriter.apply(carry(project, &self.declared(defines, version)?)?).await, what)?.transaction();
        support::declared_by(&lane.walls, pwriter, act, &crate::common::sealer_of(pwriter.wall())).await
    }
}

pub(crate) fn amount(attribute: Uuid, held: i64) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::amount(held).map_err(shown)?, Stance::Assert))
}

/// The kind version `version` of `kind` as the fixture declares it, which a start is made from (the version a start names is the typed
/// value, never a name and a number written beside each other).
pub(crate) fn kind_of(names: &Names, kind: &str, version: i64) -> Result<Version<Entity>, String> {
    let ruled = version < 2;
    let body = match kind {
        "approval" => approval(names, ruled)?,
        "credit" => credit(names, ruled)?,
        "treasury" => treasury(names)?,
        "invoice" => invoice(names)?,
        other => return Err(format!("the fixture declares no kind {other}")),
    };
    unheld_version(kind, version, &body)
}

/// Version `version` of the kind `kind` with `body`, as a project nobody moved a wall to would declare it.
pub(crate) fn unheld_version(kind: &str, version: i64, body: &Entity) -> Result<Version<Entity>, String> {
    let mut shelf = Shelf::<Entity>::of(base::id::issue());
    let mut held = None;
    for _each in 0..version {
        let (next, made) = shelf.declared(kind, body.clone()).map_err(shown)?;
        shelf = next;
        held = Some(made);
    }
    held.ok_or_else(|| String::from("a version below the first"))
}

/// A second agent: its unit and its own key, which names it.
pub(crate) struct Checker {
    pub(crate) unit: Starting,
    key: Uuid,
    secret: Vec<u8>,
}

impl Checker {
    fn key(&self, world: &World) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.unit.unit() }, &self.secret).map_err(shown)
    }

    pub(crate) fn command(&self, world: &World, reason: &str) -> Result<Command, String> {
        let mut acting = world.clone();
        acting.agent = self.unit.unit();
        Command::new(acting.received_with(self.key(world)?)?, String::from(reason), Vec::new()).map_err(shown)
    }
}

pub(crate) struct Scene {
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) lane: Lane,
    pub(crate) names: Names,
    pub(crate) log: Arc<Mutex<Vec<(Command, Outcome)>>>,
    pub(crate) pool: Beginning,
    pub(crate) checker: Checker,
    pub(crate) treasury: Uuid,
    project: Uuid,
    approval_two: (Version<Entity>, Declaring),
    credit_two: (Version<Entity>, Declaring),
    series_two: (Version<Membership>, Declaring),
}

fn limits(kind: FactType) -> Result<StatedLimits, String> {
    StatedLimits::spanned(kind, 0, 1_000_000).map_err(shown)
}

/// The approval kind: only an act that states the approval is held to it, and the agent of the act differs from the agent of the act
/// that last asserted the request.
fn approval(names: &Names, ruled: bool) -> Result<Entity, String> {
    let kind = Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.with(names.request, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.approval, Sensitivity::NotSensitive))
        .map_err(shown)?;
    if !ruled {
        return Ok(kind);
    }
    let differs = Guard::declared(Operand::ActAgent, Operator::NotEqual, Operand::AgentOfEarlier { holder: Holder::Unit, attribute: names.request }).map_err(shown)?;
    let guarded = Guard::declared(Operand::Stated(names.approval), Operator::Implies, Operand::Check(Box::new(differs))).map_err(shown)?;
    kind.ruled(guarded).map_err(shown)
}

/// The credit kind: once active, what the unit holds in the measure is at most its limit.
fn credit(names: &Names, ruled: bool) -> Result<Entity, String> {
    let kind = Entity::new(names.state, "new", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("new", "active"))
        .and_then(|entity| entity.with(names.limit, Sensitivity::NotSensitive))
        .map(|entity| entity.valued(World::sides(false, true)))
        .and_then(|entity| entity.measuring(names.measure))
        .map_err(shown)?;
    if !ruled {
        return Ok(kind);
    }
    let active = Guard::declared(Operand::Fact { holder: Holder::Unit, attribute: names.state, fact_type: FactType::Text }, Operator::Equal, Operand::Constant(FactValue::text("active").map(Value::fact).map_err(shown)?)).map_err(shown)?;
    let within = Guard::declared(Operand::Holding { holder: Holder::Unit, measure: names.measure }, Operator::LessThanOrEqual, Operand::Fact { holder: Holder::Unit, attribute: names.limit, fact_type: FactType::Amount }).map_err(shown)?;
    let guarded = Guard::declared(Operand::Check(Box::new(active)), Operator::Implies, Operand::Check(Box::new(within))).map_err(shown)?;
    kind.ruled(guarded).map_err(shown)
}

fn treasury(names: &Names) -> Result<Entity, String> {
    Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map(|entity| entity.valued(World::sides(true, true))).and_then(|entity| entity.measuring(names.measure)).map_err(shown)
}

fn invoice(names: &Names) -> Result<Entity, String> {
    Entity::new(names.state, "draft", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|entity| entity.then("draft", "issued")).and_then(|entity| entity.with(names.number, Sensitivity::NotSensitive)).map_err(shown)
}

/// The series kind: the issued invoices of a node are numbered exactly 1 to their count (minimum at least 1, maximum equal to the count,
/// distinct values equal to the count), each rule applying once the node holds an issued invoice.
fn series(names: &Names, ruled: bool) -> Result<Membership, String> {
    let issued = Filter::all().of_kind("invoice").map_err(shown)?.in_state("issued").map_err(shown)?;
    let fold = |function: Fold| Operand::Fold { function, attribute: names.number, fact_type: FactType::Number, filter: issued.clone() };
    let mut stating = Membership::stating(names.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["issued", "draft"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "issued", Count::any(), Count::any()))
        .and_then(|stating| stating.rule("open", "draft", Count::any(), Count::any()))
        .map_err(shown)?;
    if ruled {
        let not_empty = Guard::declared(Operand::Count(issued.clone()), Operator::GreaterThan, Operand::Constant(Value::fact(FactValue::number(0)))).map_err(shown)?;
        let at_least_one = Guard::declared(fold(Fold::Minimum), Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(1)))).map_err(shown)?;
        let top = Guard::declared(fold(Fold::Maximum), Operator::Equal, Operand::Count(issued.clone())).map_err(shown)?;
        let different = Guard::declared(fold(Fold::Distinct), Operator::Equal, Operand::Count(issued.clone())).map_err(shown)?;
        for rule in [at_least_one, top, different] {
            let guarded = Guard::declared(Operand::Check(Box::new(not_empty.clone())), Operator::Implies, Operand::Check(Box::new(rule))).map_err(shown)?;
            stating = stating.ruled(guarded).map_err(shown)?;
        }
    }
    stating.declared().map_err(shown)
}

/// A node kind that holds what its members are in the states `members`, with no rule on counts: the pool of seats and the authority
/// over it (a node the wall begins under a kind it holds, as every node is).
fn plain(names: &Names, members: &[&str]) -> Result<Membership, String> {
    let mut stating = Membership::stating(names.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], members, Direction::Flat).map_err(shown)?;
    for member in members {
        stating = stating.rule("open", member, Count::any(), Count::any()).map_err(shown)?;
    }
    stating.declared().map_err(shown)
}

/// Apply `command` on `writer` and keep it in `log` with what came of it.
pub(crate) async fn go(log: &Arc<Mutex<Vec<(Command, Outcome)>>>, writer: &Writer, command: Command) -> Result<Outcome, Refusal> {
    let got = writer.apply(command.clone()).await;
    if let (Ok(outcome), Ok(mut held)) = (&got, log.lock()) {
        held.push((command, outcome.clone()));
    }
    got
}

impl Scene {
    pub(crate) async fn new() -> Result<Self, String> {
        Self::on(lane().await?).await
    }

    pub(crate) async fn on(lane: Lane) -> Result<Self, String> {
        let names = Names { state: attribute::issue(), request: attribute::issue(), approval: attribute::issue(), limit: attribute::issue(), number: attribute::issue(), measure: base::id::issue() };
        let mut world = World::generic();
        world.attribute = names.state;
        world.measure = names.measure;
        let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await?;
        let declare =|attribute: Uuid, limits: &StatedLimits| FactDeclaration::parse(&attribute.to_string(), limits).map(Declare::Fact).map_err(shown);
        // The project declares every attribute the kinds name, the act that carries a kind version being judged by them (JG056).
        let named = project
            .declaring("declares the attributes the kinds name")?
            .declaring(declare(names.request, &World::any_text())?)
            .declaring(declare(names.approval, &World::any_text())?)
            .declaring(declare(names.limit, &limits(FactType::Amount)?)?)
            .declaring(declare(names.number, &limits(FactType::Number)?)?);
        ok(pwriter.apply(named).await, "the project declares the attributes the kinds name")?;
        let (shelf, approval_one) = Shelf::<Entity>::of(pwriter.wall()).declared("approval", approval(&names, true)?).map_err(shown)?;
        let (_shelf, approval_two) = shelf.declared("approval", approval(&names, false)?).map_err(shown)?;
        let (shelf, credit_one) = Shelf::<Entity>::of(pwriter.wall()).declared("credit", credit(&names, true)?).map_err(shown)?;
        let (_shelf, credit_two) = shelf.declared("credit", credit(&names, false)?).map_err(shown)?;
        let (_shelf, treasury_one) = Shelf::<Entity>::of(pwriter.wall()).declared("treasury", treasury(&names)?).map_err(shown)?;
        let (_shelf, invoice_one) = Shelf::<Entity>::of(pwriter.wall()).declared("invoice", invoice(&names)?).map_err(shown)?;
        let (shelf, series_one) = Shelf::<Membership>::of(pwriter.wall()).declared("series", series(&names, true)?).map_err(shown)?;
        let (_shelf, series_two) = shelf.declared("series", series(&names, false)?).map_err(shown)?;
        let approval_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &approval_one, "the project declares a version").await?;
        let approval_two_sealed = names.sealed(&lane, &project, &pwriter, &defines, &approval_two, "the project declares a version").await?;
        let credit_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &credit_one, "the project declares a version").await?;
        let credit_two_sealed = names.sealed(&lane, &project, &pwriter, &defines, &credit_two, "the project declares a version").await?;
        let treasury_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &treasury_one, "the project declares a version").await?;
        let invoice_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &invoice_one, "the project declares a version").await?;
        let (_shelf, pool_one) = Shelf::<Membership>::of(pwriter.wall()).declared("pool", plain(&names, &["open"])?).map_err(shown)?;
        let (_shelf, authority_one) = Shelf::<Membership>::of(pwriter.wall()).declared("authority", plain(&names, &["open", "active"])?).map_err(shown)?;
        let pool_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &pool_one, "the project declares a node kind").await?;
        let authority_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &authority_one, "the project declares a node kind").await?;
        let series_one_sealed = names.sealed(&lane, &project, &pwriter, &defines, &series_one, "the project declares a series version").await?;
        let series_two_sealed = names.sealed(&lane, &project, &pwriter, &defines, &series_two, "the project declares a series version").await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let log: Arc<Mutex<Vec<(Command, Outcome)>>> = Arc::new(Mutex::new(Vec::new()));
        let declaring = world
            .bootstrap()?
            .declaring(declare(names.request, &World::any_text())?)
            .declaring(declare(names.approval, &World::any_text())?)
            .declaring(declare(names.limit, &limits(FactType::Amount)?)?)
            .declaring(declare(names.number, &limits(FactType::Number)?)?);
        ok(go(&log, &writer, declaring.into()).await, "the wall declares its facts")?;
        let carried = [
            names.moved(pwriter.wall(), &approval_one, approval_one_sealed)?,
            names.moved(pwriter.wall(), &credit_one, credit_one_sealed)?,
            names.moved(pwriter.wall(), &treasury_one, treasury_one_sealed)?,
            names.moved(pwriter.wall(), &invoice_one, invoice_one_sealed)?,
            names.moved(pwriter.wall(), &series_one, series_one_sealed)?,
            names.moved(pwriter.wall(), &pool_one, pool_one_sealed)?,
            names.moved(pwriter.wall(), &authority_one, authority_one_sealed)?,
        ];
        for each in &carried {
            ok(go(&log, &writer, carry(&world, each)?).await, "the wall moves to a kind")?;
        }
        // The checker: a second agent holding State, with authority over a pool the maker's units join.
        let unit = Starting::of_version(&world.agent_kind()?).map_err(shown)?.stating(text(names.state, "active")?);
        let checker = Checker { unit, key: id::issue(), secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect() };
        ok(go(&log, &writer, world.starts(&checker.unit)?).await, "the checker is started")?;
        ok(go(&log, &writer, world.command("the checker's key", Vec::new())?.beginning_key(checker.key(&world)?.public())).await, "the checker's key is begun")?;
        let grants: Vec<engine::grant::Row<base::mark::Read>> = rows(&lane.walls, &writer, store::grant::Column::Table).await?;
        let granted = grants.into_iter().find(|row| row.operation() == action::operation::Operation::State).ok_or_else(|| String::from("no State grant"))?;
        let nodes: Vec<node::Header<base::mark::Read>> = rows(&lane.walls, &writer, store::node::Column::Table).await?;
        let grant_node = nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("no grant node"))?;
        ok(go(&log, &writer, world.command("grants the checker State", Vec::new())?.joining(&checker.unit, &grant_node)).await, "the checker holds State")?;
        let seed = Starting::of_version(&approval_one).map_err(shown)?.stating(text(names.state, "open")?);
        ok(go(&log, &writer, world.starts(&seed)?).await, "a seed unit is started")?;
        let begins = world.command("begins the pool", Vec::new())?;
        let pool = Beginning::by(world.wall, begins.transaction(), 0, &seed, Under::of("pool", 1).map_err(shown)?).map_err(shown)?.stating(node::fact::Ask::Fact { attribute: names.state, value: FactValue::text("open").map_err(shown)? });
        ok(go(&log, &writer, begins.beginning(pool.clone())).await, "the pool is begun")?;
        let begins = world.command("begins the authority", Vec::new())?;
        let authority = Beginning::by(world.wall, begins.transaction(), 0, &pool, Under::of("authority", 1).map_err(shown)?).map_err(shown)?.with(&checker.unit).stating(node::fact::Ask::Fact { attribute: names.state, value: FactValue::text("open").map_err(shown)? });
        ok(go(&log, &writer, begins.beginning(authority)).await, "the authority is begun")?;
        let money = Starting::of_version(&treasury_one).map_err(shown)?.stating(text(names.state, "open")?);
        ok(go(&log, &writer, world.starts(&money)?).await, "the treasury is started")?;
        Ok(Self { treasury: money.unit(), world, writer, lane, names, log, pool, checker, project: pwriter.wall(), approval_two: (approval_two, approval_two_sealed), credit_two: (credit_two, credit_two_sealed), series_two: (series_two, series_two_sealed) })
    }

    pub(crate) async fn send(&self, command: Command) -> Result<Outcome, Refusal> {
        go(&self.log, &self.writer, command).await
    }

    pub(crate) async fn applies(&self, command: Command, what: &str) -> Result<(), String> {
        ok(self.send(command).await, what)
    }

    pub(crate) async fn refuses(&self, command: Command, cause: Cause, what: &str) -> Result<(), String> {
        denied(self.send(command).await, cause, what)
    }

    /// Move the wall to version 2 of `kind`: approval, credit or series.
    pub(crate) async fn upgrade(&self, kind: &str) -> Result<(), String> {
        let carried = match kind {
            "approval" => self.names.moved(self.project, &self.approval_two.0, self.approval_two.1.clone())?,
            "credit" => self.names.moved(self.project, &self.credit_two.0, self.credit_two.1.clone())?,
            "series" => self.names.moved(self.project, &self.series_two.0, self.series_two.1.clone())?,
            other => return Err(format!("no second version of {other}")),
        };
        self.applies(carry(&self.world, &carried)?, "the wall moves to version 2").await
    }

    pub(crate) fn maker_states(&self, unit: Uuid, ask: FactAsk) -> Result<Command, String> {
        Ok(self.world.command("the maker states", Vec::new())?.changing(Changing::new(unit).stating(ask)))
    }

    pub(crate) fn checker_states(&self, unit: Uuid, ask: FactAsk) -> Result<Command, String> {
        Ok(self.checker.command(&self.world, "the checker states")?.changing(Changing::new(unit).stating(ask)))
    }

    /// The maker starts an approval unit stating a request and joins it to the pool the checker has authority over.
    pub(crate) async fn requested(&self, request: &str) -> Result<Uuid, String> {
        let start = Starting::of_version(&kind_of(&self.names, "approval", 1)?).map_err(shown)?.stating(text(self.names.state, "open")?).stating(text(self.names.request, request)?);
        self.applies(self.world.starts(&start)?, "the maker starts a unit stating a request").await?;
        self.applies(self.world.command("joins the pool", Vec::new())?.joining(&start, &self.pool), "the unit joins the pool").await?;
        Ok(start.unit())
    }

    /// A credit unit with `limit` that holds `funded` from the treasury, still in its first state.
    pub(crate) async fn lent(&self, limit: i64, funded: i64) -> Result<Uuid, String> {
        let start = Starting::of_version(&kind_of(&self.names, "credit", 1)?).map_err(shown)?.stating(text(self.names.state, "new")?).stating(amount(self.names.limit, limit)?);
        self.applies(self.world.starts(&start)?, "a credit unit starts").await?;
        if funded > 0 {
            self.applies(self.world.command("funds the unit", vec![self.path(funded, self.treasury, start.unit())?])?, "the treasury funds the unit").await?;
        }
        Ok(start.unit())
    }

    pub(crate) fn path(&self, minor: i64, from: Uuid, to: Uuid) -> Result<Move, String> {
        let held = base::amount::parse_minor(minor).map_err(shown)?;
        Move::declared(self.names.measure, held, from, to).map_err(shown)
    }

    pub(crate) fn activates(&self, unit: Uuid) -> Result<Command, String> {
        self.maker_states(unit, text(self.names.state, "active")?)
    }

    /// An invoice in `draft` numbered `held`.
    pub(crate) async fn drafted(&self, held: i64) -> Result<Starting, String> {
        let start = Starting::of_version(&kind_of(&self.names, "invoice", 1)?).map_err(shown)?.stating(text(self.names.state, "draft")?).stating(number(self.names.number, held));
        self.applies(self.world.starts(&start)?, "an invoice is drafted").await?;
        Ok(start)
    }

    /// A series node begun by `first`, its other invoices joined.
    pub(crate) async fn series_of(&self, first: &Starting, others: &[&Starting]) -> Result<Beginning, String> {
        let command = self.world.command("begins a series", Vec::new())?;
        let mut node = Beginning::by(self.world.wall, command.transaction(), 0, first, Under::of("series", 1).map_err(shown)?).map_err(shown)?;
        for other in others {
            node = node.with(*other);
        }
        let node = node.stating(node::fact::Ask::Fact { attribute: self.names.state, value: FactValue::text("open").map_err(shown)? });
        self.applies(command.beginning(node.clone()), "a series begins").await?;
        Ok(node)
    }

    pub(crate) fn issues(&self, invoice: &Starting) -> Result<Command, String> {
        self.maker_states(invoice.unit(), text(self.names.state, "issued")?)
    }
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(held).map_err(shown)?, Stance::Assert))
}
