//! The engine over a fresh database, the founding of a wall on it, and the rows of its tables read back.

use crate::carry::ProjectWall;
use crate::outcome::{applied, ok};
use crate::world::World;
use base::id::{self, Uuid};
use engine::read::Read;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sea_query::{Iden, TableName, TableRef};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;
use std::sync::Arc;
use support::failure::Failure;
use support::project::{sealer, sealer_of};
use store::stored::Stored;
use transaction::Header;

/// The text of `DATABASE_URL`.
///
/// # Errors
/// `DATABASE_URL` is unset or is not text.
pub fn database_url() -> Result<String, Failure> {
    std::env::var("DATABASE_URL").map_err(|why| Failure::variable("DATABASE_URL", why))
}

/// A database of its own on the server `DATABASE_URL` names: created, connected and migrated, never shared with a test, under
/// an engine whose wall keys are held by a key service of its own (design.md E4), which is returned with it, resuming against the
/// anchor `unsigned`.
///
/// # Errors
/// As `fresh_with`.
pub async fn fresh(connections: u32) -> Result<(Walls, String, Arc<dyn engine::keys::KeyService>), Failure> {
    fresh_with(connections, engine::keys::empty(), unsigned()).await
}

/// The anchor an engine resumes a wall against: the store of signed heads and the sealer's key (design.md E5, section 11). The
/// store holds no head, so a wall opens as it was founded.
#[must_use]
pub fn unsigned() -> engine::walls::Anchor {
    let key = sealer().key();
    engine::walls::Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)
}

/// As `fresh`, under the key service of another engine (the same wall keys on a second database, as a replay needs) and the
/// anchor given.
///
/// # Errors
/// `DATABASE_URL` unset or without a database name; the database could not be created, connected or migrated.
pub async fn fresh_with(connections: u32, keys: Arc<dyn engine::keys::KeyService>, anchor: engine::walls::Anchor) -> Result<(Walls, String, Arc<dyn engine::keys::KeyService>), Failure> {
    let base = database_url()?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| Failure::missing("database name", "DATABASE_URL"))?;
    let name = format!("eng_{}", id::issue()).replace('-', "");
    let url = format!("{server}/{name}");
    Postgres::create_database(&url).await?;
    let service: Arc<dyn engine::keys::KeyService> = keys.clone();
    let walls = Walls::connect(&url, connections, service, anchor).await?;
    walls.migrate().await?;
    Ok((walls, url, keys))
}

/// The engine of the walls of some worlds on one fresh database, its key service and its url.
#[derive(Debug, Clone)]
pub struct Lane {
    pub walls: Arc<Walls>,
    pub keys: Arc<dyn engine::keys::KeyService>,
    pub url: String,
}

/// Found the wall of `world` on the engine `walls`: its writer, and the transaction of its founding act.
///
/// # Errors
/// The refusal of the foundation, of the world's key or of its founding act, or the act is not applied.
pub async fn found_wall(walls: &Walls, world: &mut World, clock: Clock) -> Result<(Writer, Uuid), Failure> {
    let foundation = walls.foundation(clock).await?;
    world.wall = foundation.wall();
    if world.projecting {
        world.project = world.wall;
    }
    world.first_agent_of()?;
    let (writer, outcome) = Box::pin(walls.found(foundation, world.origin_key()?.public(), world.founding()?)).await?;
    let done = applied(Ok(outcome.clone()), "the founding act")?;
    *world.founded.lock()? = Some(outcome);
    Ok((writer, done.transaction()))
}

/// Found a wall of `world` on the engine `walls`: as `Lane::found`. The project that holds the agent kind is founded first, a wall of
/// its own whose founding act declares the kind; the world's founding act moves to it carrying that act sealed (design.md 4.7).
///
/// # Errors
/// As `found_wall`, for the project or for the wall; the project's declaring act cannot be read back sealed.
pub async fn found_in(walls: &Walls, world: &mut World, clock: Clock) -> Result<Writer, Failure> {
    if !world.projecting && world.declaring.is_none() {
        let mut project = world.project_world();
        let (writer, declared) = Box::pin(found_wall(walls, &mut project, Clock::System)).await?;
        world.project = project.wall;
        world.declaring = Some(support::declared_by(walls, &writer, declared, &sealer_of(writer.wall())).await?);
    }
    Ok(Box::pin(found_wall(walls, world, clock)).await?.0)
}

/// Found `world` as a project on the engine `walls`: its world as the project (`World::projected`), its writer, and the project's
/// wall, the one value kinds are defined by.
///
/// # Errors
/// As `found_wall`; the founding act cannot be read back sealed.
pub async fn found_project(walls: &Walls, world: World, clock: Clock) -> Result<(World, Writer, ProjectWall), Failure> {
    let mut world = world.projected();
    let (writer, declared) = Box::pin(found_wall(walls, &mut world, clock)).await?;
    let founding = support::declared_by(walls, &writer, declared, &sealer_of(writer.wall())).await?;
    let wall = ProjectWall::of(writer.wall(), founding);
    Ok((world, writer, wall))
}

/// Found a wall of `world` under `project` on the engine `walls`: as `found_in`, with the project the one given.
///
/// # Errors
/// As `found_in`.
pub async fn found_under(walls: &Walls, project: &ProjectWall, world: &mut World, clock: Clock) -> Result<Writer, Failure> {
    world.project = project.wall();
    world.declaring = Some(project.founding().clone());
    found_in(walls, world, clock).await
}

/// A world a lane founds a wall of: how it founds it, and the key and the founding act a replay of the wall founds it with. Each test
/// folder whose world is its own implements it, so the lane is one.
pub trait Walled: Sized {
    /// Found a wall of `world` on `walls` on `clock`.
    fn found_on(walls: &Arc<Walls>, world: &mut Self, clock: Clock) -> impl Future<Output = Result<Writer, Failure>>;

    /// The origin's private key.
    ///
    /// # Errors
    /// The key's refusal.
    fn walled_key(&self) -> Result<trigger::key::OriginKey, Failure>;

    /// The founding act of the world's wall, the same each time it is asked for.
    ///
    /// # Errors
    /// The act's refusal.
    fn walled_founding(&self) -> Result<engine::command::Command, Failure>;
}

impl Walled for World {
    /// As `found_in`; a world that `mounts` has its project mounted first (`crate::mounted::mount`).
    async fn found_on(walls: &Arc<Walls>, world: &mut Self, clock: Clock) -> Result<Writer, Failure> {
        if world.mounts && !world.projecting && world.declaring.is_none() {
            crate::mounted::mount(walls, world).await?;
        }
        found_in(walls, world, clock).await
    }

    fn walled_key(&self) -> Result<trigger::key::OriginKey, Failure> {
        self.origin_key()
    }

    fn walled_founding(&self) -> Result<engine::command::Command, Failure> {
        self.founding()
    }
}

impl Lane {
    /// Found a wall of `world` on `clock`: the engine issues the wall and the world takes its id; the origin's public key and the
    /// world's founding act are written in one transaction, and its private key never reaches the engine.
    ///
    /// # Errors
    /// As `Walled::found_on`.
    pub async fn found<W: Walled>(&self, world: &mut W, clock: Clock) -> Result<Writer, Failure> {
        W::found_on(&self.walls, world, clock).await
    }

    /// Found `world` as a project on `clock`: its world as the project (`World::projected`), its writer, and the project's wall, the one
    /// value kinds are defined by.
    ///
    /// # Errors
    /// As the function `found_project`.
    pub async fn found_project(&self, world: World, clock: Clock) -> Result<(World, Writer, ProjectWall), Failure> {
        found_project(&self.walls, world, clock).await
    }

    /// Found a wall of `world` under `project` on `clock`: the world's founding act moves to the project's kind carrying the project's
    /// founding act sealed, so every kind the project defines is one this wall may move to.
    ///
    /// # Errors
    /// As the function `found_under`.
    pub async fn found_under(&self, project: &ProjectWall, world: &mut World, clock: Clock) -> Result<Writer, Failure> {
        found_under(&self.walls, project, world, clock).await
    }

    /// A lane on a database of its own under this lane's key service: what a replay of this lane's walls needs.
    ///
    /// # Errors
    /// As `fresh_with`.
    pub async fn sharing(&self) -> Result<Lane, Failure> {
        let (walls, url, keys) = fresh_with(16, Arc::clone(&self.keys), unsigned()).await?;
        Ok(Lane { walls: Arc::new(walls), keys, url })
    }

    /// Found again the wall a recorded transaction `by` belongs to, on this lane's database, for a replay on `clock`.
    ///
    /// # Errors
    /// The refusal of the world's key or founding act or of the engine, or the act is not applied.
    pub async fn refound<W: Walled>(&self, world: &W, by: &Header<engine::cause::Cause, base::mark::Read>, clock: Clock) -> Result<Writer, Failure> {
        let (writer, outcome) = self.walls.refound(by, clock, world.walled_key()?.public(), world.walled_founding()?).await?;
        ok(Ok(outcome), "the founding act of the replay")?;
        Ok(writer)
    }
}

/// A lane of 16 connections.
///
/// # Errors
/// As `fresh`.
pub async fn lane() -> Result<Lane, Failure> {
    lane_of(16).await
}

/// A lane whose pool holds `connections`.
///
/// # Errors
/// As `fresh`.
pub async fn lane_of(connections: u32) -> Result<Lane, Failure> {
    let (walls, url, keys) = fresh(connections).await?;
    Ok(Lane { walls: Arc::new(walls), keys, url })
}

/// That `table`, the name a caller gives a unit's table by, is the table of the unit `S` the call reads: a call that names one
/// unit's table and reads another is refused.
///
/// # Errors
/// The unit's table has no name or is no plain table, or its name is not `table`'s.
pub fn belongs<S: Stored>(table: &dyn Iden) -> Result<(), Failure> {
    let named = S::table().get_table_name().cloned().ok_or_else(|| Failure::missing("name of the unit's table", table.unquoted()))?;
    let TableRef::Table(TableName(_, name), _) = &named else {
        return Err(Failure::missing("plain table of the unit", &named));
    };
    if name.inner() == table.unquoted() { Ok(()) } else { Err(Failure::unequal("the table of the unit read", &name.inner(), table.unquoted())) }
}

/// Every row of one unit's table, read back as the unit's own type.
///
/// # Errors
/// As `belongs`, or the read's refusal.
pub async fn rows<S: store::stored::Reads>(walls: &Walls, by: &Writer, table: impl Iden + 'static) -> Result<Vec<S>, Failure>
where
    Refusal: From<S::Refusal>,
{
    belongs::<S>(&table)?;
    Ok(walls.select::<S>(by, &Read::<S>::of()?).await?)
}

/// A recorded transaction of `wall` on `walls`: what a writer reopening the wall takes the wall from.
///
/// # Errors
/// The read's refusal, or the wall has no recorded transaction.
pub async fn recorded(walls: &Walls, by: &Writer) -> Result<Header<engine::cause::Cause, base::mark::Read>, Failure> {
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(walls, by, store::transaction::Column::Table).await?;
    headers.into_iter().next().ok_or_else(|| Failure::missing("recorded transaction of this wall", &by.wall()))
}

/// The trigger the recorded transaction `tx` was made under.
///
/// # Errors
/// The read's refusal, or no recorded transaction has this id.
pub async fn trigger_of(walls: &Walls, by: &Writer, tx: Uuid) -> Result<Uuid, Failure> {
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(walls, by, store::transaction::Column::Table).await?;
    headers.into_iter().find(|header| header.id() == tx).map(|header| header.trigger()).ok_or_else(|| Failure::missing("recorded transaction of this id", &tx))
}

/// An engine over the database at `url`, its wall keys held by `keys`, resuming against the anchor `unsigned`.
///
/// # Errors
/// The database could not be connected.
pub async fn connect(url: &str, connections: u32, keys: Arc<dyn engine::keys::KeyService>) -> Result<Walls, Failure> {
    let service: Arc<dyn engine::keys::KeyService> = keys;
    Ok(Walls::connect(url, connections, service, unsigned()).await?)
}

/// A lane under the key service `keys`: what a replay of another lane's wall needs.
///
/// # Errors
/// As `fresh_with`.
pub async fn lane_under(connections: u32, keys: Arc<dyn engine::keys::KeyService>) -> Result<Lane, Failure> {
    let (walls, url, keys) = fresh_with(connections, keys, unsigned()).await?;
    Ok(Lane { walls: Arc::new(walls), keys, url })
}

/// The unit a table's column names reads back as, so a count names the table and the engine counts the unit's rows.
pub trait Counted: Iden + Clone + 'static {
    /// The unit whose table this is.
    type Row: Stored<Column = Self>;
}

/// How many rows a table holds.
///
/// # Errors
/// As `belongs`, or the count's refusal.
pub async fn count<T: Counted>(walls: &Walls, by: &Writer, table: T) -> Result<i64, Failure> {
    belongs::<T::Row>(&table)?;
    Ok(walls.count::<T::Row>(by, &Read::<T::Row>::of()?).await?)
}

macro_rules! counted {
    ($($column:ty => $row:ty),+ $(,)?) => {
        $(impl Counted for $column {
            type Row = $row;
        })+
    };
}

counted! {
    store::record::start::StartColumn => record::start::Start,
    store::record::state::VersionColumn => record::state::VersionRow,
    store::record::fact::FactColumn => record::fact::FactRow,
    store::record::value::HoldingColumn => record::value::HoldingRow,
    store::transaction::Column => Header<engine::cause::Cause, base::mark::Lent>,
    engine::repeat::RepeatColumn => engine::repeat::RepeatRow,
    store::transaction::fact::Column => transaction::fact::Row<'static>,
    store::transaction::path::Column => transaction::path::Row<'static>,
    store::trigger::Column => trigger::Row<'static>,
    store::trigger::fact::Column => trigger::fact::Row<'static>,
    store::trigger::key::KeyColumn => trigger::key::KeyRow,
    store::action::Column => action::Row,
    store::action::fact::Column => action::fact::Row<'static>,
    store::action::node::Column => action::node::Row<engine::cause::Cause>,
    store::node::Column => node::Header,
    store::node::FactColumn => node::FactRow,
    store::node::change::Column => node::change::Change,
    store::declaration::fact::FactDeclarationColumn => engine::declaration::fact::FactDeclarationRow,
    engine::sealing::BlockColumn => engine::sealing::BlockRow,
}

/// How many rows a table holds on the database at `url`, counted around the engine by a statement of its own: for a wall that was
/// never founded, which has no writer to read by.
///
/// # Errors
/// The database could not be connected, or refused the statement.
pub async fn outside_count(url: &str, table: impl Iden + 'static) -> Result<i64, Failure> {
    use sqlx::Connection;
    let (sql, _values) = sea_query::Query::select().expr(sea_query::Func::count(sea_query::Expr::col(sea_query::Asterisk))).from(table).build(sea_query::PostgresQueryBuilder);
    let mut connection = sqlx::postgres::PgConnection::connect(url).await?;
    Ok(sqlx::query_scalar::<_, i64>(engine::store::Prepared::checked(sql)).fetch_one(&mut connection).await?)
}

/// The node row of the grant node that grants `operation` on this wall.
///
/// # Errors
/// The read's refusal, no grant node grants the operation, or that node has no row.
pub async fn grant_node(walls: &Walls, by: &Writer, operation: action::operation::Operation) -> Result<node::Header<base::mark::Read>, Failure> {
    let grants: Vec<engine::grant::Row<base::mark::Read>> = rows(walls, by, store::grant::Column::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| Failure::missing("grant node for this operation", &operation))?;
    let nodes: Vec<node::Header<base::mark::Read>> = rows(walls, by, store::node::Column::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| Failure::missing("node row of the grant node", &granted.node()))
}

/// The act node row of the act whose transaction is `transaction`.
///
/// # Errors
/// The read's refusal, or the transaction has no act node.
pub async fn act_node(walls: &Walls, by: &Writer, transaction: Uuid) -> Result<action::node::Row<engine::cause::Cause, base::mark::Read>, Failure> {
    let acts: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(walls, by, store::action::node::Column::Table).await?;
    acts.into_iter().find(|row| row.transaction() == transaction).ok_or_else(|| Failure::missing("act node of the transaction", &transaction))
}

/// The cause of an act whose agent holds no grant for its operation.
#[must_use]
pub fn not_granted() -> engine::cause::Cause {
    engine::cause::Cause::of_node(node::refusal::Refusal::NotGranted)
}

/// A wall founded on a lane by `found`: the world as founded, its writer, the start of its first agent, its founding act and what
/// came of it, for a replay of the wall, and the project's founded wall that declared its agent kind, when it is not the project.
#[derive(Debug)]
pub struct Founded {
    pub world: World,
    pub writer: Writer,
    pub agent: engine::command::Starting,
    pub founding: engine::command::Command,
    pub outcome: engine::outcome::Outcome,
    pub project: Option<Box<Founded>>,
    /// That project's wall as the value its kinds are defined by, when the wall is not the project.
    pub defines: Option<ProjectWall>,
}

/// Found the wall of `world` on `lane` as it stands.
async fn founded_wall(lane: &Lane, mut world: World) -> Result<Founded, Failure> {
    let (writer, _founding) = Box::pin(found_wall(&lane.walls, &mut world, Clock::System)).await?;
    let agent = world.first_agent.clone().ok_or_else(|| Failure::missing("first agent of the founded wall", &world.wall))?;
    let (founding, outcome) = (world.founding()?, world.founded()?);
    Ok(Founded { world, writer, agent, founding, outcome, project: None, defines: None })
}

/// Found a wall of `world` on `lane` whose founding act grants the first agent `operations` only. The project that holds the agent
/// kind is founded first, a wall of its own of the world's attributes and measures, whose founding act declares the kind and grants
/// every operation; the world's founding act moves to it carrying that act sealed (design.md 4.7).
///
/// # Errors
/// As `found_wall`, for the project or for the wall; the project's declaring act cannot be read back sealed.
pub async fn found(lane: &Lane, mut world: World, operations: &[action::operation::Operation]) -> Result<Founded, Failure> {
    world.withheld = engine::grant::operations().filter(|operation| !operations.contains(operation)).collect();
    if world.projecting || world.declaring.is_some() {
        return founded_wall(lane, world).await;
    }
    let project = founded_wall(lane, world.project_world()).await?;
    let declared = applied(Ok(project.outcome.clone()), "the project's founding act")?.transaction();
    world.project = project.world.wall;
    let founding = support::declared_by(&lane.walls, &project.writer, declared, &sealer_of(project.writer.wall())).await?;
    let defines = ProjectWall::of(project.writer.wall(), founding.clone());
    world.declaring = Some(founding);
    let mut founded = founded_wall(lane, world).await?;
    founded.project = Some(Box::new(project));
    founded.defines = Some(defines);
    Ok(founded)
}

/// Every start row of the wall `writer` writes.
///
/// # Errors
/// The read's refusal.
pub async fn start_rows(walls: &Walls, writer: &Writer) -> Result<Vec<record::start::Start<base::mark::Read>>, Failure> {
    Ok(walls.select::<record::start::Start<base::mark::Read>>(writer, &Read::<record::start::Start<base::mark::Read>>::of()?).await?)
}

/// The versions of `unit` the wall `writer` writes holds, in the order read.
///
/// # Errors
/// The read's refusal.
pub async fn versions_of(walls: &Walls, writer: &Writer, unit: Uuid) -> Result<Vec<i64>, Failure> {
    let rows: Vec<record::state::VersionRow<base::mark::Read>> = walls.select(writer, &Read::<record::state::VersionRow<base::mark::Read>>::of()?).await?;
    Ok(rows.iter().filter(|row| row.unit() == unit).map(record::state::VersionRow::<base::mark::Read>::version).collect())
}

/// What holds the writers of several walls, each by its place.
pub trait Writers {
    /// The writer of the wall at `wall`.
    ///
    /// # Errors
    /// When there is no wall at `wall`.
    fn writer(&self, wall: usize) -> Result<&Writer, Failure>;

    /// What came of `sent`, applied by the writer of the wall at `wall`.
    fn send(&self, wall: usize, sent: engine::command::Command) -> impl Future<Output = Result<Result<engine::outcome::Outcome, Refusal>, Failure>> {
        async move { Ok(self.writer(wall)?.apply(sent).await) }
    }
}

/// A lane of one world with its wall's one writer founded on `clock`: the engine issues the wall and the world takes it from the
/// writer.
///
/// # Errors
/// As `lane`, or as `Walled::found_on`.
pub async fn founded<W: Walled>(world: &mut W, clock: Clock) -> Result<(Lane, Writer), Failure> {
    let lane = lane().await?;
    let writer = lane.found(world, clock).await?;
    Ok((lane, writer))
}
