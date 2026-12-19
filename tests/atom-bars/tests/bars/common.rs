//! What every atom check shares: a fresh database made through the migrator, one wall's origin and its signed triggers, the
//! commands the checks send, every table of the five atoms read back through the atoms' own types, and a superuser outside
//! the engine who changes rows with statements sea-query builds. The engine's own test helpers live in its test binary, which
//! no other crate can reach, so the few this crate needs are written here. Tests use no assert macro (clippy.toml): each
//! returns `Result<(), String>`.

use unit::records::Stateful;
use base::text;
use base::id as measure;
use base::id as attribute;
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::command::{Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::outcome::{Outcome};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use node::fact::{Ask, Decision};
use node::{FactRow as NodeFactRow, Header as NodeHeader};
use store::node::{Column as NodeColumn, FactColumn as NodeFactColumn};
use base::fact::{FactValue, FactType};
use record::fact::Stance;
use record::value::{Permit, Sides};
use sea_query::{PostgresQueryBuilder};
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::sync::Arc;
use store::transaction::Column as TransactionColumn;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use trigger::{Trigger};
use base::id::{self, Uuid};
use transaction::Header;
pub(crate) use fixture::lane::{Lane, Walled, lane, recorded, rows};
pub(crate) use fixture::image::{sorted, triggers};
pub(crate) use fixture::outcome::refused;
pub(crate) use support::project::sealer_of;
pub(crate) use fixture::lane::founded;
pub(crate) use fixture::outcome::{applied, ok, run, shown};
pub(crate) use fixture::world::{AGENT, AGENT_STATE};
pub(crate) use fixture::shared::{id_is};


/// One wall's origin and the ids its triggers name.
#[derive(Debug, Clone)]
pub(crate) struct World {
    pub(crate) wall: Uuid,
    pub(crate) origin: Uuid,
    pub(crate) key: Uuid,
    pub(crate) secret: Vec<u8>,
    pub(crate) agent: Uuid,
    pub(crate) action: Uuid,
    pub(crate) measure: Uuid,
    pub(crate) attribute: Uuid,
    /// The unit every value of the tests comes from: it may owe and hold, and is started by `opens_treasury`, one command.
    treasury: Option<Starting>,
    /// The project wall that declares the kinds the wall moves to: made by `Lane::found`, which also seals what it declared.
    project: Uuid,
    /// Whether this world's wall is a project wall: it declares its own kinds and moves to none.
    own_project: bool,
    /// The project's declaring act of each kind the wall moves to, by the kind's name, sealed by the project's wall.
    sealed: std::collections::BTreeMap<String, engine::kind_rules::declaring::Declaring>,
    /// The first agent of the wall: the unit its founding act starts; every trigger of the world names it.
    first_agent: Option<Starting>,
    /// The founding act of the wall it was made for, kept so that a replay of the wall founds it with the same act.
    founding: Arc<std::sync::Mutex<Option<(Uuid, Command)>>>,
    /// What came of the founding act of the world's wall.
    founded: Arc<std::sync::Mutex<Option<Outcome>>>,
}

impl World {
    pub(crate) fn new() -> Self {
        let attribute = attribute::issue();
        Self {
            wall: id::issue(),
            origin: id::issue(),
            key: id::issue(),
            secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect(),
            agent: id::issue(),
            first_agent: None,
            project: id::issue(),
            own_project: false,
            sealed: std::collections::BTreeMap::new(),
            action: id::issue(),
            measure: measure::issue(),
            attribute,
            treasury: None,
            founding: Arc::new(std::sync::Mutex::new(None)),
            founded: Arc::new(std::sync::Mutex::new(None)),
        }
    }

    /// The version of the agent kind the founding act carries: the generic kind of every actor, its state the agent state attribute, and the world's attribute, not sensitive.
    pub(crate) fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, String> {
        let body = unit::agent::Agent::new(AGENT_STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|body| body.with(self.attribute, unit::records::Sensitivity::NotSensitive))
            .map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.project).declared(AGENT, body).map_err(shown)?.1)
    }

    /// The Entity kind of the units of these tests that hold value: its state and the world's attribute, the world's measure and both
    /// sides open (a unit may owe and may hold). The wall moves to it by `moves_to`.
    pub(crate) fn holder(&self) -> Result<unit::shelf::Version<unit::records::Entity>, String> {
        self.holding("holder", Self::open())
    }

    /// The Entity kind of a unit that may hold but never owe, beside `holder`.
    pub(crate) fn tight_holder(&self) -> Result<unit::shelf::Version<unit::records::Entity>, String> {
        self.holding("tight holder", Self::tight())
    }

    /// An Entity kind of the world's project, named `name`, that declares the world's measure and `sides`.
    fn holding(&self, name: &str, sides: Sides) -> Result<unit::shelf::Version<unit::records::Entity>, String> {
        let body = unit::records::Entity::new(AGENT_STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|body| body.with(self.attribute, unit::records::Sensitivity::NotSensitive))
            .and_then(|body| body.valued(sides).measuring(self.measure))
            .map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::records::Entity>::of(self.project).declared(name, body).map_err(shown)?.1)
    }

    /// The two declarations the founding act makes, each one the kinds name: the world's attribute and the agent state.
    fn declarations(&self) -> Result<[FactDeclaration; 2], String> {
        let taken = FactDeclaration::parse(&self.attribute.to_string(), &Self::limits(FactType::Text)).map_err(shown)?;
        let state = FactDeclaration::parse(&AGENT_STATE.to_string(), &Self::limits(FactType::Text)).map_err(shown)?;
        Ok([taken, state])
    }

    /// The act in which the wall moves to `kind`, a version of the world's project: it states the version's facts as the action's, as
    /// a wall's move does (design.md 4.7). The wall has declared the world's measure before (`bootstrap`).
    pub(crate) fn moves_to(&self, kind: &unit::shelf::Version<unit::records::Entity>, reason: &str) -> Result<Command, String> {
        let declaring = self.sealed_kind(kind.name())?;
        let carried = engine::kind_rules::carried::Carried::moved(self.project, kind, declaring, &self.declarations()?).map_err(shown)?;
        let mut command = self.command(reason, Vec::new())?;
        for fact in carried.facts().map_err(shown)? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The project's sealed declaring act of the kind `name`.
    fn sealed_kind(&self, name: &str) -> Result<engine::kind_rules::declaring::Declaring, String> {
        self.sealed.get(name).cloned().ok_or_else(|| format!("the project declared no kind {name:?}: the world's wall is founded by Lane::found"))
    }

    /// Make the first agent and the treasury for the wall `wall`: each is pinned to the agent kind, and the world's agent is the unit
    /// the first agent starts.
    pub(crate) fn first_agent_of(&mut self, wall: Uuid) -> Result<(), String> {
        self.wall = wall;
        if self.own_project {
            self.project = wall;
        }
        let first = Starting::of_version(&self.agent_kind()?).map_err(shown)?;
        self.agent = first.unit();
        self.first_agent = Some(first);
        let text = text::parse("a treasury").map_err(shown)?;
        self.treasury = Some(Starting::of_version(&self.holder()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, FactValue::text(text).map_err(shown)?, Stance::Assert)));
        Ok(())
    }

    /// The founding act of the wall: it starts the first agent and grants it every operation the tests call.
    pub(crate) fn founds(&self) -> Result<Command, String> {
        let first = self.first_agent.clone().ok_or_else(|| String::from("the first agent is made when the wall is known"))?;
        let carried = if self.own_project {
            engine::kind_rules::carried::Carried::declared(self.project, &self.agent_kind()?, &self.declarations()?)
        } else {
            engine::kind_rules::carried::Carried::moved(self.project, &self.agent_kind()?, self.sealed_kind(AGENT)?, &self.declarations()?)
        }
        .map_err(shown)?;
        let mut founding = engine::command::Founding::new(self.received()?, String::from("founds the wall"), first, &carried).map_err(shown)?;
        let [taken, state] = self.declarations()?;
        founding = founding.declaring(taken).declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        engine::command::Command::try_from(founding).map_err(shown)
    }

    /// The founding act of this world's wall, made once for the wall: the same act every time it is asked for, so that a replay
    /// of the wall founds it with the act the first run did.
    pub(crate) fn founding(&self) -> Result<Command, String> {
        let mut held = self.founding.lock().map_err(shown)?;
        if let Some((wall, command)) = held.as_ref()
            && *wall == self.wall
        {
            return Ok(command.clone());
        }
        let command = self.founds()?;
        *held = Some((self.wall, command.clone()));
        Ok(command)
    }

    /// What came of the founding act of this world's wall: the outcome `Lane::found` was given.
    pub(crate) fn founded(&self) -> Result<Outcome, String> {
        self.founded.lock().map_err(shown)?.clone().ok_or_else(|| String::from("the world's wall was not founded"))
    }

    /// The first command of a wall: it declares this world's measure.
    pub(crate) fn bootstrap(&self) -> Result<DeclaringCommand, String> {
        let held = measure::parse(&self.measure.to_string()).map_err(shown)?;
        Ok(self.declaring("declares what the units of the tests state and hold")?.declaring(Declare::Measure(held)))
    }

    /// The widest limits a fact of `tag` takes, so a test's fact is held to its type and no narrower.
    pub(crate) fn limits(tag: FactType) -> StatedLimits {
        match tag {
            FactType::Time => StatedLimits::time(0, i64::MAX),
            FactType::Amount => StatedLimits::amount(-i64::MAX, i64::MAX),
            FactType::YesNo => StatedLimits::yes_no(0, 1),
            FactType::Text => StatedLimits::text(0, 1_048_576, engine::declaration::format::every()),
            FactType::Bytes => StatedLimits::bytes(0, 1_048_576),
            FactType::Number => StatedLimits::number(i64::MIN, i64::MAX),
            FactType::Decimal => StatedLimits::decimal(8, -i64::MAX, i64::MAX),
        }
    }

    /// A command that declares and ends and does nothing else: its reason only.
    pub(crate) fn declaring(&self, reason: &str) -> Result<DeclaringCommand, String> {
        DeclaringCommand::new(self.received()?, String::from(reason)).map_err(shown)
    }

    /// A command that declares `attribute` as a yes or no: the declaration an approval stated under it is held to.
    pub(crate) fn declares_flag(&self, attribute: Uuid) -> Result<DeclaringCommand, String> {
        let declaration = FactDeclaration::parse(&attribute.to_string(), &Self::limits(FactType::YesNo)).map_err(shown)?;
        Ok(self.declaring("declares a yes or no")?.declaring(Declare::Fact(declaration)))
    }

    /// The decision of a deciding act as a fact of its node, checked against a yes or no declared for `attribute` here; the
    /// engine holds it to what the wall itself declares.
    pub(crate) fn approval(attribute: Uuid, decision: Decision) -> Result<Ask, String> {
        let declaration = FactDeclaration::parse(&attribute.to_string(), &Self::limits(FactType::YesNo)).map_err(shown)?;
        Ok(Ask::from(declaration.approve(decision).map_err(shown)?))
    }

    /// The origin's private key: it stays with the origin, the engine is given its public key only (`Lane::found`).
    pub(crate) fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    /// A key of this origin with another secret: a proof made with it is not the origin's.
    pub(crate) fn forged_key(&self) -> Result<OriginKey, String> {
        let other: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &other).map_err(shown)
    }

    /// The signer of `key`, with a custom key of its own: a value-moving ask carries one.
    pub(crate) fn received_with(&self, key: OriginKey) -> Result<Signer, String> {
        let id = id::issue();
        let custom = format!("key-{id}");
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::Key(custom.clone())).map_err(shown)
    }

    /// The origin's own signer.
    pub(crate) fn received(&self) -> Result<Signer, String> {
        self.received_with(self.origin_key()?)
    }

    /// A command whose act's node states `fact`, with no record row.
    pub(crate) fn command_as(&self, fact: Ask, reason: &str) -> Result<Command, String> {
        Ok(Command::new(self.received()?, String::from(reason), Vec::new()).map_err(shown)?.stating(fact))
    }

    /// A command with no record row.
    pub(crate) fn command(&self, reason: &str, moves: Vec<record::path::Move>) -> Result<Command, String> {
        Command::new(self.received()?, String::from(reason), moves).map_err(shown)
    }

    pub(crate) fn fact(&self, text: &str) -> Result<FactAsk, String> {
        Ok(FactAsk::new(self.attribute, FactValue::text(text::parse(text).map_err(shown)?).map_err(shown)?, Stance::Assert))
    }

    /// A unit that may owe and may hold.
    pub(crate) const fn open() -> Sides {
        Sides::declare(Permit::Allowed, Permit::Allowed)
    }

    /// A unit that may hold but never owe.
    pub(crate) const fn tight() -> Sides {
        Sides::declare(Permit::Refused, Permit::Allowed)
    }

    /// The unit every value of the tests comes from (design.md, section 5: value enters only through a unit declared to owe).
    pub(crate) fn treasury(&self) -> Result<Uuid, String> {
        self.treasury.clone().map(|starting| starting.unit()).ok_or_else(|| String::from("the treasury is made when the wall is known"))
    }

    /// The command that starts the treasury: a command of its own, since a command holds one primitive (design.md 4.2).
    pub(crate) fn opens_treasury(&self) -> Result<Command, String> {
        Ok(self.command("starts the treasury", Vec::new())?.starting(self.treasury.clone().ok_or_else(|| String::from("the treasury is made when the wall is known"))?))
    }

    /// The fact that puts a unit in its agent kind's one state.
    pub(crate) fn active(&self) -> Result<FactAsk, String> {
        Ok(FactAsk::new(AGENT_STATE, FactValue::text(text::parse("active").map_err(shown)?).map_err(shown)?, Stance::Assert))
    }

    /// The start of a unit of the kind `kind` of this world with its state and one fact and no value; the engine issued its unit's id,
    /// and the kind gave its sides.
    pub(crate) fn starting(&self, kind: &unit::shelf::Version<unit::records::Entity>) -> Result<Starting, String> {
        Ok(Starting::of_version(kind).map_err(shown)?.stating(self.active()?).stating(self.fact("a name")?))
    }

    /// A command that sends `starting`.
    pub(crate) fn starts(&self, starting: &Starting) -> Result<Command, String> {
        Ok(self.command("start", Vec::new())?.starting(starting.clone()))
    }

    /// A command whose act's node states `fact`, that starts an open unit.
    pub(crate) fn starts_as(&self, fact: Ask, reason: &str) -> Result<Command, String> {
        Ok(self.command_as(fact, reason)?.starting(self.starting(&self.holder()?)?))
    }

    /// A command that starts an open unit, and the id the engine issued to the unit.
    pub(crate) fn start(&self) -> Result<(Command, Uuid), String> {
        let starting = self.starting(&self.holder()?)?;
        let unit = starting.unit();
        Ok((self.starts(&starting)?, unit))
    }

    /// A command that moves `minor` into `unit`, a unit of the kind `kind` (a negative number takes it out): one path from the treasury,
    /// a unit of the holder kind, and nothing else. The leg is built from the two kind versions, which both declare the measure.
    pub(crate) fn change(&self, unit: Uuid, kind: &unit::shelf::Version<unit::records::Entity>, minor: i64) -> Result<Command, String> {
        let amount = base::amount::parse_minor(minor).map_err(shown)?;
        let holder = self.holder()?;
        let leg = engine::kind_rules::judge::Declared::between(self.measure, self.treasury()?, &holder, unit, kind).map_err(shown)?;
        self.command("change", vec![leg.moving(amount).map_err(shown)?])
    }
}

/// A lane of one world with its wall's one writer founded on the system clock, the world's first command applied.
pub(crate) async fn one(world: &mut World) -> Result<(Lane, Writer), String> {
    let (lane, writer) = founded(world, Clock::System).await?;
    ok(writer.apply(world.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
    ok(writer.apply(world.moves_to(&world.holder()?, "moves to the holder kind")?).await, "the second command moves the wall to the kind of its units that hold value")?;
    ok(writer.apply(world.opens_treasury()?).await, "the third command starts the treasury")?;
    Ok((lane, writer))
}

/// The rows of the atoms the engine's own image leaves out, and the triggers and transactions they meet, each read back as
/// its atom's type.
#[derive(Debug)]
pub(crate) struct Acts {
    pub(crate) triggers: Vec<Trigger<base::mark::Read>>,
    pub(crate) headers: Vec<Header<engine::cause::Cause, base::mark::Read>>,
    pub(crate) actions: Vec<ActionRow<base::mark::Read>>,
    pub(crate) nodes: Vec<NodeHeader<base::mark::Read>>,
    pub(crate) node_facts: Vec<NodeFactRow<base::mark::Read>>,
    pub(crate) memberships: Vec<Change<base::mark::Read>>,
    /// Each act's node row: the operation it called and the transaction it holds. The members of an act node are derived, not rows
    /// (design.md section 3), so the node of an act is read from here.
    pub(crate) act_nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>>,
}

pub(crate) async fn acts(walls: &Walls, by: &Writer) -> Result<Acts, String> {
    Ok(Acts {
        triggers: triggers(walls, by).await?,
        headers: rows(walls, by, TransactionColumn::Table).await?,
        actions: rows(walls, by, ActionColumn::Table).await?,
        nodes: rows(walls, by, NodeColumn::Table).await?,
        node_facts: rows(walls, by, NodeFactColumn::Table).await?,
        memberships: rows(walls, by, MembershipColumn::Table).await?,
        act_nodes: rows(walls, by, store::action::node::Column::Table).await?,
    })
}

/// A superuser outside the engine, changing rows with statements sea-query builds: the engine's own store offers no update.
#[derive(Debug)]
pub(crate) struct Tamper {
    pool: PgPool,
}

impl Tamper {
    pub(crate) async fn on(lane: &Lane) -> Result<Self, String> {
        Ok(Self { pool: PgPoolOptions::new().max_connections(1).connect(&lane.url).await.map_err(shown)? })
    }

    pub(crate) async fn update(&self, statement: &mut sea_query::UpdateStatement) -> Result<(), String> {
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = engine::bind::Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&self.pool).await.map_err(shown)?;
        if done.rows_affected() == 0 { Err(format!("the tampering touched no row: {sql}")) } else { Ok(()) }
    }
}

impl Walled for World {
    /// Found a wall of `world` on `clock`: a project wall of its own first declares the kinds the world's wall moves to (the agent
    /// kind in its founding act, the holders in acts of theirs), and the world takes the project and each kind's declaring act as the
    /// project's wall sealed it; then the engine issues the wall and the world takes its id, and the origin's public key and the
    /// world's founding act are written in one transaction.
    async fn found_on(walls: &Arc<Walls>, world: &mut Self, clock: Clock) -> Result<Writer, String> {
        let mut project = World::new();
        project.attribute = world.attribute;
        project.measure = world.measure;
        project.own_project = true;
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        project.first_agent_of(foundation.wall())?;
        let (pwriter, outcome) = walls.found(foundation, project.origin_key()?.public(), project.founding()?).await.map_err(shown)?;
        let founding = applied(Ok(outcome), "the project's founding act")?.transaction();
        let sealer = sealer_of(pwriter.wall());
        let mut sealed = std::collections::BTreeMap::new();
        let _agent = sealed.insert(String::from(AGENT), support::declared_by(walls, &pwriter, founding, &sealer).await?);
        for kind in [project.holder()?, project.tight_holder()?] {
            let carried = engine::kind_rules::carried::Carried::declared(project.project, &kind, &project.declarations()?).map_err(shown)?;
            let mut command = project.command("declares a kind", Vec::new())?;
            for fact in carried.facts().map_err(shown)? {
                command = command.action_stating(fact);
            }
            let act = applied(pwriter.apply(command).await, "the project declares a kind")?.transaction();
            let _kind = sealed.insert(kind.name().to_owned(), support::declared_by(walls, &pwriter, act, &sealer).await?);
        }
        world.project = project.project;
        world.sealed = sealed;
        let foundation = walls.foundation(clock).await.map_err(shown)?;
        world.first_agent_of(foundation.wall())?;
        let (writer, outcome) = walls.found(foundation, world.origin_key()?.public(), world.founding()?).await.map_err(shown)?;
        ok(Ok(outcome.clone()), "the founding act")?;
        *world.founded.lock().map_err(shown)? = Some(outcome);
        Ok(writer)
    }

    fn walled_key(&self) -> Result<OriginKey, String> {
        self.origin_key()
    }

    fn walled_founding(&self) -> Result<Command, String> {
        self.founding()
    }
}
