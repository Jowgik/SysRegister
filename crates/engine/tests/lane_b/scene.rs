//! What the four items share: a project wall that declares kind versions, a business wall that moves to them, the attributes the
//! kinds name, one kind of each generic class, the starts of units under them, and the read-back of the rows a check looks at.

use unit::records::Stateful;
use crate::common::{Lane, World, applied, lane, ok, rows};
use engine::bind::Param;
use sea_query::{PostgresQueryBuilder, UpdateStatement};
use seal::publish::Publication;
use sqlx::postgres::PgPoolOptions;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use engine::sealing::{BlockColumn, BlockRow};
use seal::verify::Report;
use record::fact::Stance;
use record::start::Start;
use store::action::fact::Column as ActionFactColumn;
use support::failure::Failure;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership};
use unit::records::Sensitivity;
use unit::shelf::{Body, Shelf, Version};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The name of the agent kind of a developer's account.
pub(crate) const ACCOUNT: &str = "account";
/// The name of the membership kind.
pub(crate) const GROUP: &str = "group";

/// The attributes of the kinds the checks declare.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) state: Uuid,
    pub(crate) price: Uuid,
    pub(crate) asking: Uuid,
    pub(crate) stray: Uuid,
    pub(crate) account: Uuid,
    pub(crate) node_state: Uuid,
}

impl Names {
    /// The proof that declarations stand for every attribute the checks' kinds name, the ones the scene declares.
    pub(crate) fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, Failure> {
        let words = World::any_text();
        let declarations: Vec<FactDeclaration> = [self.state, self.price, self.asking, self.stray, self.account, self.node_state]
            .iter()
            .map(|attribute| Ok(FactDeclaration::parse(&attribute.to_string(), &words)?))
            .collect::<Result<_, Failure>>()?;
        Ok(declarations)
    }

    pub(crate) fn new() -> Self {
        Self { state: base::id::issue(), price: base::id::issue(), asking: base::id::issue(), stray: base::id::issue(), account: base::id::issue(), node_state: base::id::issue() }
    }
}

/// A project wall and a business wall on one database.
#[derive(Debug)]
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) defines: fixture::ProjectWall,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) names: Names,
}

/// The kind of an account: an agent that states a name, and a state.
pub(crate) fn account(names: &Names) -> Result<Agent, Failure> {
    Ok(Agent::new(names.state, "active", Sensitivity::NotSensitive, unit::access::Access::Open).and_then(|agent| agent.with(names.account, Sensitivity::NotSensitive))?)
}

/// The kind of a group: a node in the state open, of members in the state active, any count on both sides.
pub(crate) fn group(names: &Names) -> Result<Membership, Failure> {
    Ok(Membership::stating(names.node_state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(unit::membership::Stating::declared)?)
}

impl Scene {
    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, Failure> {
        let lane = lane().await?;
        let names = Names::new();
        let mut projected = World::generic();
        projected.attribute = names.state;
        projected.founded_with = Self::project_facts(&names)?;
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let mut world = World::generic();
        world.attribute = names.state;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, defines, world, writer, names })
    }

    /// The command that declares every attribute the kinds name.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, Failure> {
        self.named(self.world.bootstrap()?)
    }

    /// `declaring` with every attribute the kinds name declared.
    fn named(&self, declaring: DeclaringCommand) -> Result<DeclaringCommand, Failure> {
        let mut declaring = declaring;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name besides the wall's state, each with its limits: the one list the business wall's setup and the
    /// project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
        let words = World::any_text();
        let numbers = StatedLimits::number(0, 1_000_000);
        let mut facts = Vec::new();
        for attribute in [names.account, names.node_state] {
            facts.push(FactDeclaration::parse(&attribute.to_string(), &words)?);
        }
        for attribute in [names.price, names.asking, names.stray] {
            facts.push(FactDeclaration::parse(&attribute.to_string(), &numbers)?);
        }
        Ok(facts)
    }

    /// What the project wall's founding declares beside the state, which its agent kind declares by the world's attribute: every
    /// attribute the kinds name, so the declaration door (JG056) admits each kind it carries, with no act after the founding.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, Failure> {
        Self::facts(names)
    }

    /// A project and a business wall: the business wall declares every attribute the kinds name, and holds no kind yet.
    pub(crate) async fn new() -> Result<Self, Failure> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes")?;
        Ok(scene)
    }

    /// A start of a unit of the account kind, stating nothing yet: its kind and its sides are the version's own.
    pub(crate) fn account_start(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.version_of(ACCOUNT, account(&self.names)?)?)?)
    }

    /// The command by which the wall moves to `version`: the project declares it first, and the move carries the project's sealed
    /// declaring act (`support::declared_by`).
    pub(crate) async fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, Failure> {
        let declared = self.defines.defines(version, &self.names.standing_declarations()?)?;
        let act = applied(self.pwriter.apply(carry(&self.project, &declared)?).await, "the project declares a kind")?.transaction();
        let sealed = support::declared_by(&self.lane.walls, &self.pwriter, act, &crate::common::sealer_of(self.pwriter.wall())).await?;
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, sealed, &self.names.standing_declarations()?)?)
    }

    /// The project declares `version`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, Failure> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body)?;
        ok(self.writer.apply(self.moving(&version).await?).await, "the wall moves to a kind")?;
        Ok(version)
    }

    /// The two kinds a node is begun with: the group kind of a node and the account kind of its first member, each declared in the
    /// project and taken by the wall.
    pub(crate) async fn five(&self) -> Result<(), Failure> {
        let _group = self.hold(GROUP, group(&self.names)?).await?;
        let _account = self.hold(ACCOUNT, account(&self.names)?).await?;
        Ok(())
    }

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, Failure> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// Every action fact row of `writer`'s wall, printed and sorted.
    pub(crate) async fn fact_rows(&self, writer: &Writer) -> Result<Vec<String>, Failure> {
        let facts: Vec<action::fact::Row<'static, Read>> = rows(&self.lane.walls, writer, ActionFactColumn::Table).await?;
        let mut printed: Vec<String> = facts.iter().map(|row| format!("{row:?}")).collect();
        printed.sort();
        Ok(printed)
    }
}

impl Scene {
    /// The report of the seal's verification of `writer`'s wall, whole.
    pub(crate) async fn findings(&self, writer: &Writer) -> Result<Report<engine::refusal::Refusal>, Failure> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await?)
    }

    /// The blocks of `writer`'s wall, in the order the seal wrote them: each its commit's number and what it seals.
    pub(crate) async fn blocks(&self, writer: &Writer) -> Result<Vec<BlockRow<Read>>, Failure> {
        rows(&self.lane.walls, writer, BlockColumn::Table).await
    }

    /// Runs `statement`, an update built around the engine (the engine has none), and returns the rows it touched.
    pub(crate) async fn around(&self, statement: &UpdateStatement) -> Result<u64, Failure> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let done = query.execute(&pool).await?;
        pool.close().await;
        Ok(done.rows_affected())
    }

}

impl Scene {

}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, Failure> {
    times.sort_unstable();
    let place = times.len().checked_mul(99).and_then(|held| held.checked_div(100)).ok_or_else(|| Failure::overflow("the place of the 99th percentile"))?;
    times.get(place).copied().ok_or_else(|| Failure::missing("time at the 99th percentile", &*times))
}

/// How many of `count` were done in `ms` milliseconds, a second.
pub(crate) fn per_second(count: usize, ms: u128) -> Result<u128, Failure> {
    u128::try_from(count)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the count done a second in the time passed").within(&(count, ms)))
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, Failure> {
    Ok(FactAsk::new(attribute, FactValue::text(held)?, Stance::Assert))
}

impl Project for Scene {
    fn project(&self) -> Uuid {
        self.pwriter.wall()
    }
}
