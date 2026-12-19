//! The read of the walls' founding acts.

use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Work};
use crate::walls::door::Walls;
use action::operation::Operation;
use base::id::Uuid;
use sea_query::{Expr, ExprTrait, Query};
use std::collections::BTreeMap;
use store::action::node::Column as ActNodeColumn;
use store::stored::{Cell, Stored};

impl Walls {
    /// The founding act of every wall the record holds, read back from the act nodes: an act that called `Operation::Found` is
    /// only ever written applied (a founding refused leaves nothing, `Writer::found_with`), and a wall has one. The walls are the key
    /// service's (`KeyService::issued`), each read on its own; each row is checked against its tag under its wall's key (design.md
    /// E4). A wall issued and not founded, or founded on another database of the same key service, has no founding act here and adds
    /// none.
    ///
    /// # Errors
    /// The key service's refusal of its list; the database library's refusal, or the action unit's refusal of a row it cannot read;
    /// `RowTagFailed` when a row's tag is not its row's; `WallKeyUnavailable` when the key of a row's wall is destroyed, or when
    /// the record founded a wall the key service does not list.
    pub async fn foundings(&self) -> Result<Vec<action::node::Row<crate::cause::Cause, base::mark::Read>>, Refusal> {
        let mut foundings = Vec::new();
        let issued = self.keys.issued().await?;
        if !self.founded_here().await?.is_subset(&issued) {
            return Err(Refusal::WallKeyUnavailable);
        }
        for wall in issued {
            foundings.extend(self.select_open(wall, Self::founding_acts(wall)?).await?);
        }
        Ok(foundings)
    }

    /// The read of the founding act of `wall`: its act nodes that called `Operation::Found`.
    pub(super) fn founding_acts(wall: Uuid) -> Result<Selected, Refusal> {
        let found = Query::select()
            .columns(<action::node::Row<crate::cause::Cause, base::mark::Read>>::columns())
            .from(ActNodeColumn::Table)
            .and_where(Expr::col(ActNodeColumn::Operation).eq(Cell::Int(Operation::Found.number()).value()))
            .to_owned();
        Prepared::select(&found)?.of_wall::<action::node::Row<crate::cause::Cause, base::mark::Read>>(wall)
    }

    /// Every wall a founding act names, once, with whether its founding act holds under its own key: a wall whose key is destroyed,
    /// or with a founding row whose tag fails, carries its refusal and leaves the others as they are. The walls are the key
    /// service's, each read on its own (`foundings`); the rows are read before the wall's key is asked for, so a wall with no founding
    /// act here, issued and never founded or founded on another database of the same key service, is not listed whatever its key.
    ///
    /// The record's own list of the walls it founded (`founded_here`) is held against it, so no founded wall is passed over: one the key
    /// service does not list carries `WallKeyUnavailable` (the key database empty, another's, or an older copy), and one it lists whose
    /// founding act is gone is given to be opened, where its seal is judged.
    ///
    /// # Errors
    /// The key service's refusal of its list; the database library's refusal, or the action unit's refusal of a row it cannot read.
    pub(super) async fn founded_walls(&self) -> Result<BTreeMap<Uuid, Result<(), Refusal>>, Refusal> {
        let issued = self.keys.issued().await?;
        let mut walls = BTreeMap::new();
        for wall in self.founded_here().await? {
            let held = if issued.contains(&wall) { Ok(()) } else { Err(Refusal::WallKeyUnavailable) };
            let _once = walls.insert(wall, held);
        }
        for wall in issued {
            let rows = self.rows_open::<action::node::Row<crate::cause::Cause, base::mark::Read>>(wall, &Self::founding_acts(wall)?).await?;
            for (founding, held) in Work::read_each::<action::node::Row<crate::cause::Cause, base::mark::Read>>(rows, self.keys.as_ref()).await? {
                match held {
                    Ok(()) => {
                        let _first = walls.entry(founding.wall()).or_insert(Ok(()));
                    }
                    Err(refused) => {
                        let _earlier = walls.insert(founding.wall(), Err(refused));
                    }
                }
            }
        }
        Ok(walls)
    }
}
