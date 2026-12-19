//! Reads the grant nodes of a wall.

use super::granted::Granted;
use super::table::Read;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use std::collections::BTreeMap;
use store::stored::Cell;

impl Walls {
    /// Every grant node of the wall `by` serves, each with the operation it grants, its scope as stored (`Clauses`) and, for each member
    /// it has had, the last change of its (grant, member) by its sequence, whose step says whether the member holds the grant now.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails.
    pub async fn grants(&self, by: &Writer) -> Result<Vec<Granted>, Refusal> {
        let rows: Vec<crate::grant::Row<base::mark::Read>> = self.select(by, &Read::<crate::grant::Row<base::mark::Read>>::of()?).await?;
        let mut granted: BTreeMap<Uuid, Granted> = rows.into_iter().map(|row| (row.node(), Granted { row, holders: Vec::new() })).collect();
        if granted.is_empty() {
            return Ok(Vec::new());
        }
        let asked = Read::<node::change::Change<base::mark::Read>>::of()?.among(store::node::change::Column::Node, granted.keys().map(|node| Cell::Id(*node)).collect());
        let changes: Vec<node::change::Change<base::mark::Read>> = self.select(by, &asked).await?;
        let mut last: BTreeMap<(Uuid, Uuid), node::change::Change<base::mark::Read>> = BTreeMap::new();
        for change in changes {
            let key = (change.node(), change.member().id());
            let later = match last.get(&key) {
                Some(held) => held.sequence() < change.sequence(),
                None => true,
            };
            if later {
                let _earlier = last.insert(key, change);
            }
        }
        for ((grant, _member), change) in last {
            if let Some(held) = granted.get_mut(&grant) {
                held.holders.push(change);
            }
        }
        Ok(granted.into_values().collect())
    }
}
