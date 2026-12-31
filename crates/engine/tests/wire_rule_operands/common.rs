//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use engine::walls::Walls;
use engine::writer::Writer;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use support::failure::Failure;
use transaction::Header;
pub(crate) use fixture::image::{triggers};
pub(crate) use fixture::lane::{recorded, rows, trigger_of};
pub(crate) use fixture::outcome::{applied, denied, ok, run};
pub(crate) use fixture::lane::unsigned;
pub(crate) use support::project::sealer_of;
pub(crate) use fixture::image::{sorted};
pub(crate) use fixture::world::World;
pub(crate) use fixture::lane::Lane;
pub(crate) use fixture::lane::lane;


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

/// The speed floor of a write, founder-rulings.md 2026-11-09 (R15): 500 writes a second. `acts` acts, each one write, took `ms`
/// milliseconds; the error holds the measured rate.
pub(crate) fn writes_floor(acts: usize, ms: u128) -> Result<(), Failure> {
    const FLOOR_WRITES_A_SECOND: u128 = 500;
    let rate = u128::try_from(acts)?.checked_mul(1000).and_then(|scaled| scaled.checked_div(ms)).ok_or_else(|| Failure::overflow("the writes a second"))?;
    if rate < FLOOR_WRITES_A_SECOND { Err(Failure::unequal("the writes a second, at least the floor (founder-rulings.md, R15)", &FLOOR_WRITES_A_SECOND, &rate).within(&(acts, "acts in ms", ms))) } else { Ok(()) }
}
