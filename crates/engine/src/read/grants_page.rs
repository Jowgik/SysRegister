//! Reads the grant nodes of a wall a page at a time.

use super::after_node::AfterNode;
use crate::grant::Row;
use crate::refusal::Refusal;
use crate::store::Prepared;
use crate::walls::Walls;
use crate::writer::Writer;
use base::mark::Read;
use sea_query::{Expr, ExprTrait, Order, Query};
use store::grant::Column;
use store::stored::{Cell, Stored};

impl Walls {
    /// At most `wanted` grant nodes of the wall `by` serves, in the order of their ids from `since` on, each with the operation it grants
    /// and its scope as stored (`Clauses`): one statement the table's primary key (wall, node) answers. Who holds a grant is the members of
    /// its node, read as any node's are.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails or whose scope does not read back.
    pub async fn grants_page(&self, by: &Writer, since: AfterNode, wanted: u64) -> Result<Vec<Row<Read>>, Refusal> {
        let mut statement = Query::select();
        let _columns = statement.columns(Row::<Read>::columns()).from(Column::Table);
        match since {
            AfterNode::First => {}
            AfterNode::Past(node) => {
                let _past = statement.and_where(Expr::col(Column::Node).gt(Cell::Id(node).value()));
            }
        }
        let _ordered = statement.order_by(Column::Node, Order::Asc).limit(wanted);
        self.select_open::<Row<Read>>(by.wall(), Prepared::select(&statement)?.of_wall::<Row<Read>>(by.wall())?).await
    }
}
