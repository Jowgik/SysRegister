//! The keyed reads of the memberships (docs/design.md, section 3: "Current members and count are keyed reads."). The last
//! row of a (node, member) is the row of its highest sequence, and the last row of a node is the row of its highest place:
//! each is one select ordered by that number and limited to one row, on the table's own unique keys, never a scan of a
//! node's or a member's history.

use base::mark::Read;
use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Work};
use base::id::Uuid;
use store::node::change::Column;
use node::member::Member;
use node::roster::Roster;
use store::stored::{Cell, Stored};
use store::wall;
use sea_query::{Expr, ExprTrait, Order, Query};
use node::change::Change;



impl Work {
    fn last_of_node(&self, node: Uuid) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(Change::<Read>::columns())
                .from(Column::Table)
                .and_where(wall::holds(self.wall(), Column::Wall))
                .and_where(Expr::col(Column::Node).eq(Expr::val(Cell::Id(node).value())))
                .order_by(Column::Place, Order::Desc)
                .limit(1)
                .to_owned(),
        )
    }

    fn last_of_member(&self, node: Uuid, member: &Member) -> Result<Selected, Refusal> {
        Prepared::select(
            &Query::select()
                .columns(Change::<Read>::columns())
                .from(Column::Table)
                .and_where(wall::holds(self.wall(), Column::Wall))
                .and_where(Expr::col(Column::Node).eq(Expr::val(Cell::Id(node).value())))
                .and_where(Expr::col(Column::Reference(member.atom())).eq(Expr::val(Cell::Id(member.id()).value())))
                .order_by(Column::Sequence, Order::Desc)
                .limit(1)
                .to_owned(),
        )
    }

    /// The roster of the nodes and the (node, member) pairs given, from their last rows alone.
    ///
    /// # Errors
    /// The database's refusal, or the node unit's refusal of a stored row.
    pub(crate) async fn roster_of(&mut self, nodes: &[Uuid], pairs: &[(Uuid, Member)]) -> Result<Roster, Refusal> {
        let mut last: Vec<Change<Read>> = Vec::new();
        for node in nodes {
            last.extend(self.select::<Change<Read>>(self.last_of_node(*node)?).await?);
        }
        for (node, member) in pairs {
            last.extend(self.select::<Change<Read>>(self.last_of_member(*node, member)?).await?);
        }
        Ok(Roster::from_latest(self.wall(), &last)?)
    }
}
