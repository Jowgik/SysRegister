//! The read of one attribute across the walls.

use crate::read::Read;
use crate::refusal::Refusal;
use crate::store::Prepared;
use crate::walls::door::Walls;
use crate::walls::holds::Holds;
use base::id::Uuid;
use record::fact::FactRow;
use std::collections::BTreeMap;
use store::record::fact::FactColumn;
use store::stored::Cell;

impl Walls {
    /// Every wall a founding act names, in the order of its id, with what it holds of `attribute`: the one read of a fact across the
    /// walls that needs no writer, for a decision made before any wall is opened (the host's gate, `control::prove`). Each wall's rows
    /// are read under its own key and held to it; a wall whose founding act does not hold is `Unreadable`, and the others are read as
    /// they are.
    ///
    /// # Errors
    /// As `founded_walls`; the database library's refusal; `RowTagFailed` when a fact row's tag is not its row's;
    /// `WallKeyUnavailable` when the service holds no key of a wall.
    pub async fn holding(&self, attribute: Uuid) -> Result<BTreeMap<Uuid, Holds<FactRow<base::mark::Read>>>, Refusal> {
        let mut walls = BTreeMap::new();
        for (wall, founded) in self.founded_walls().await? {
            let holds = match founded {
                Ok(()) => {
                    let asked = Read::<FactRow<base::mark::Read>>::of()?.equals(FactColumn::Attribute, Cell::Id(attribute));
                    let rows: Vec<FactRow<base::mark::Read>> = self.select_open(wall, Prepared::select(&asked.rows())?.of_wall::<FactRow<base::mark::Read>>(wall)?).await?;
                    match rows.into_iter().next() {
                        Some(row) => Holds::Stated(row),
                        None => Holds::Silent,
                    }
                }
                Err(_unread) => Holds::Unreadable,
            };
            let _none = walls.insert(wall, holds);
        }
        Ok(walls)
    }
}
