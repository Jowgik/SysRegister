//! The declarations that stand in a wall.

use crate::{Front, Opened};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::declaration::end::{Endable as _, Ended as _, Ending};
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, FactEndRow};
use engine::declaration::measure::{MeasureEndRow, MeasureRow};
use engine::declaration::refusal::FactRefusal;
use engine::read::Read;
use engine::walls::Walls;
use std::collections::{BTreeMap, BTreeSet};

impl Front {
    /// The fact declarations that stand in the wall `opened`, by attribute: the wall's declaration rows less the ones an end names, as the
    /// writer holds them.
    pub(crate) async fn standing(&self, opened: &Opened) -> Result<BTreeMap<Uuid, FactDeclaration>, Refusal> {
        standing_of(self.walls(&opened.environment), opened).await
    }

    /// The measures that stand in the wall `opened`, by id: the wall's declaration rows less the ones an end names, as the writer holds them.
    pub(crate) async fn standing_measures(&self, opened: &Opened) -> Result<BTreeSet<Uuid>, Refusal> {
        let walls = self.walls(&opened.environment);
        let rows: Vec<MeasureRow<Marked>> = walls.select(&opened.writer, &Read::<MeasureRow<Marked>>::of()?).await?;
        let ends: Vec<MeasureEndRow<Marked>> = walls.select(&opened.writer, &Read::<MeasureEndRow<Marked>>::of()?).await?;
        let ended: BTreeMap<Ending, MeasureEndRow<Marked>> = ends.into_iter().map(|row| (row.ends(), row)).collect();
        let standing = MeasureRow::<Marked>::standing(opened.writer.wall(), rows, &ended).map_err(|refusal| Refusal::from(FactRefusal::from(refusal)))?;
        Ok(standing.into_keys().collect())
    }
}

/// The fact declarations that stand in the wall `opened` of the engine `walls` (`Front::standing`): the one reading, also for the platform
/// wall as the front reopens it, before the front is made.
///
/// # Errors
/// The engine's refusals of the reads and of declarations that do not hold together.
pub(crate) async fn standing_of(walls: &Walls, opened: &Opened) -> Result<BTreeMap<Uuid, FactDeclaration>, Refusal> {
    let rows: Vec<FactDeclarationRow<Marked>> = walls.select(&opened.writer, &Read::<FactDeclarationRow<Marked>>::of()?).await?;
    let ends: Vec<FactEndRow<Marked>> = walls.select(&opened.writer, &Read::<FactEndRow<Marked>>::of()?).await?;
    let ended: BTreeMap<Ending, FactEndRow<Marked>> = ends.into_iter().map(|row| (row.ends(), row)).collect();
    let standing = FactDeclarationRow::<Marked>::standing(opened.writer.wall(), rows, &ended).map_err(|refusal| Refusal::from(FactRefusal::from(refusal)))?;
    Ok(standing.into_iter().map(|(attribute, row)| (attribute, row.declaration().clone())).collect())
}
