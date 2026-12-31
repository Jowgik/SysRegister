//! Every table of the record read back, each row sorted by its printed form, so two databases compare by what they hold.

use crate::lane::rows;
use engine::walls::Walls;
use engine::writer::Writer;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use support::failure::Failure;
use trigger::fact::Row as TriggerFactRow;
use trigger::{Row as TriggerRow, Trigger};
use transaction::Header;

/// Every trigger of the wall, each row held to its leaf with its facts: the way a stored trigger is read back.
///
/// # Errors
/// The read's refusal, or a stored trigger that does not hold to its leaf.
pub async fn triggers(walls: &Walls, by: &Writer) -> Result<Vec<Trigger<base::mark::Read>>, Failure> {
    let held: Vec<TriggerRow<'_, base::mark::Read>> = rows(walls, by, store::trigger::Column::Table).await?;
    let facts: Vec<TriggerFactRow<'_, base::mark::Read>> = rows(walls, by, store::trigger::fact::Column::Table).await?;
    let mut checked = Vec::with_capacity(held.len());
    for row in held {
        let own = facts.iter().filter(|fact| fact.trigger() == row.id()).cloned().map(TriggerFactRow::into_fact).collect();
        checked.push(row.checked(own)?);
    }
    Ok(checked)
}

/// Every table of the record, each row sorted by its printed form, so two databases compare by what they hold.
#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    pub units: Vec<String>,
    pub versions: Vec<String>,
    pub facts: Vec<String>,
    pub holdings: Vec<String>,
    pub triggers: Vec<String>,
    pub headers: Vec<String>,
    pub paths: Vec<String>,
}

/// The rows, each printed, in order.
#[must_use]
pub fn sorted<S: std::fmt::Debug>(rows: &[S]) -> Vec<String> {
    let mut shown_rows: Vec<String> = rows.iter().map(|row| format!("{row:?}")).collect();
    shown_rows.sort();
    shown_rows
}

/// The image of the seven tables of the record on `walls`.
///
/// # Errors
/// The read's refusal, or a stored trigger that does not hold to its leaf.
pub async fn image(walls: &Walls, writer: &Writer) -> Result<Image, Failure> {
    Ok(Image {
        units: sorted(&rows::<Start<base::mark::Read>>(walls, writer, store::record::start::StartColumn::Table).await?),
        versions: sorted(&rows::<VersionRow<base::mark::Read>>(walls, writer, store::record::state::VersionColumn::Table).await?),
        facts: sorted(&rows::<FactRow<base::mark::Read>>(walls, writer, store::record::fact::FactColumn::Table).await?),
        holdings: sorted(&rows::<HoldingRow<base::mark::Read>>(walls, writer, store::record::value::HoldingColumn::Table).await?),
        triggers: sorted(&triggers(walls, writer).await?),
        headers: sorted(&rows::<Header<engine::cause::Cause, base::mark::Read>>(walls, writer, store::transaction::Column::Table).await?),
        paths: sorted(&rows::<transaction::path::Row<'_, base::mark::Read>>(walls, writer, store::transaction::path::Column::Table).await?),
    })
}
