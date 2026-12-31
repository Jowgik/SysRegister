//! Gate 7, Membership: what every check of this target shares (the harness of `crates/engine/tests/kinds_record/common.rs`, kept to
//! what these checks use): a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use engine::kind_rules::carried::Carried;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use std::sync::Arc;
use base::id::Uuid;
use support::failure::Failure;
use transaction::Header;
pub(crate) use fixture::image::{triggers};
pub(crate) use fixture::lane::{recorded, rows, trigger_of};
pub(crate) use fixture::outcome::{denied, ok, refused, run};
pub(crate) use fixture::lane::{fresh, fresh_with, unsigned};
pub(crate) use fixture::image::{sorted};
pub(crate) use fixture::world::World;
pub(crate) use fixture::sealed::{Sealed};


/// The engine of the walls of some worlds on one fresh database, its key service and its url.
pub(crate) struct Lane {
    pub(crate) walls: Arc<Walls>,
    pub(crate) keys: Arc<dyn engine::keys::KeyService>,
}

impl Lane {
    /// Found `world` as a project on `clock`: as `fixture::lane::found_project`.
    pub(crate) async fn found_project(&self, world: World, clock: Clock) -> Result<(World, Writer, fixture::ProjectWall), Failure> {
        fixture::lane::found_project(&self.walls, world, clock).await
    }

    /// Found a wall of `world` under `project` on `clock`: as `fixture::lane::found_under`, the project that holds the agent kind the
    /// one given (design.md 4.7).
    pub(crate) async fn found_under(&self, project: &fixture::ProjectWall, world: &mut World, clock: Clock) -> Result<Writer, Failure> {
        fixture::lane::found_under(&self.walls, project, world, clock).await
    }
}

impl Lane {
    /// A lane on a database of its own under this lane's key service: what a replay of this lane's walls needs.
    pub(crate) async fn sharing(&self) -> Result<Lane, Failure> {
        let (walls, _url, keys) = fresh_with(16, Arc::clone(&self.keys), unsigned()).await?;
        Ok(Lane { walls: Arc::new(walls), keys })
    }

    /// Found again the wall a recorded transaction `by` belongs to, on this lane's database, for a replay on `clock`.
    pub(crate) async fn refound(&self, world: &World, by: &Header<engine::cause::Cause, base::mark::Read>, clock: Clock) -> Result<Writer, Failure> {
        let (writer, outcome) = self.walls.refound(by, clock, world.origin_key()?.public(), world.founding()?).await?;
        ok(Ok(outcome), "the founding act of the replay")?;
        Ok(writer)
    }
}

pub(crate) async fn lane() -> Result<Lane, Failure> {
    lane_of(16).await
}

/// A lane whose pool holds `connections`.
pub(crate) async fn lane_of(connections: u32) -> Result<Lane, Failure> {
    let (walls, _url, keys) = fresh(connections).await?;
    Ok(Lane { walls: Arc::new(walls), keys })
}

/// Every table of the record, each row sorted by its printed form, so two databases compare by what they hold.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Image {
    pub(crate) units: Vec<String>,
    pub(crate) versions: Vec<String>,
    pub(crate) facts: Vec<String>,
    pub(crate) holdings: Vec<String>,
    pub(crate) triggers: Vec<String>,
    pub(crate) headers: Vec<String>,
    pub(crate) paths: Vec<String>,
    pub(crate) nodes: Vec<String>,
    pub(crate) node_versions: Vec<String>,
    pub(crate) node_facts: Vec<String>,
    pub(crate) node_current: Vec<String>,
    pub(crate) memberships: Vec<String>,
}

pub(crate) async fn image(walls: &Walls, writer: &Writer) -> Result<Image, Failure> {
    Ok(Image {
        units: sorted(&rows::<Start<base::mark::Read>>(walls, writer, store::record::start::StartColumn::Table).await?),
        versions: sorted(&rows::<VersionRow<base::mark::Read>>(walls, writer, store::record::state::VersionColumn::Table).await?),
        facts: sorted(&rows::<FactRow<base::mark::Read>>(walls, writer, store::record::fact::FactColumn::Table).await?),
        holdings: sorted(&rows::<HoldingRow<base::mark::Read>>(walls, writer, store::record::value::HoldingColumn::Table).await?),
        triggers: sorted(&triggers(walls, writer).await?),
        headers: sorted(&rows::<Header<engine::cause::Cause, base::mark::Read>>(walls, writer, store::transaction::Column::Table).await?),
        paths: sorted(&rows::<transaction::path::Row<'_, base::mark::Read>>(walls, writer, store::transaction::path::Column::Table).await?),
        nodes: sorted(&rows::<node::Header<base::mark::Read>>(walls, writer, store::node::Column::Table).await?),
        node_versions: sorted(&rows::<node::VersionRow<base::mark::Read>>(walls, writer, store::node::VersionColumn::Table).await?),
        node_facts: sorted(&rows::<node::FactRow<base::mark::Read>>(walls, writer, store::node::FactColumn::Table).await?),
        node_current: sorted(&rows::<node::Current<base::mark::Read>>(walls, writer, store::node::CurrentColumn::Table).await?),
        memberships: sorted(&rows::<node::change::Change<base::mark::Read>>(walls, writer, store::node::change::Column::Table).await?),
    })
}

/// The declarations of the wall of `writer` that stand, read from its stored rows: what `Carried::read` holds a stored act's kind version to.
pub(crate) async fn standing_terms(lane: &Lane, writer: &Writer) -> Result<engine::declaration::Terms, Failure> {
    let declared: Vec<engine::declaration::fact::FactDeclarationRow<base::mark::Read>> = rows(&lane.walls, writer, store::declaration::fact::FactDeclarationColumn::Table).await?;
    let ends: Vec<engine::declaration::fact::FactEndRow<base::mark::Read>> = rows(&lane.walls, writer, store::declaration::end::Ends::Fact).await?;
    Ok(engine::declaration::Terms::of(writer.wall(), declared, &ends.into_iter().map(|end| (engine::declaration::end::Ended::ends(&end), end)).collect(), Vec::new(), &std::collections::BTreeMap::new())?)
}

/// The kind version the facts of one sealed act state, read as the writer reads an action's facts: held to the declarations in `standing`.
pub(crate) fn carried_from(held: &std::collections::BTreeMap<Uuid, base::fact::FactValue>, standing: &engine::declaration::Terms) -> Result<Carried, Failure> {
    let stated = fixture::shared::act_facts(held.iter().filter(|(attribute, _value)| Carried::owns(**attribute)).map(|(attribute, value)| (*attribute, value)))?;
    match Carried::read(&stated, &[], |_asked| Ok(standing.clone()))? {
        Some(carried) => Ok(carried),
        None => Err(Failure::missing("kind version stated by the act", &stated)),
    }
}
