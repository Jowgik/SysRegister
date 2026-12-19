//! Reads the nodes a member has joined, a page at a time.

use super::after_node::AfterNode;
use crate::refusal::Refusal;
use crate::store::Prepared;
use crate::walls::Walls;
use crate::writer::Writer;
use base::mark::Read;
use node::change::Change;
use node::member::Member;
use sea_query::{Expr, ExprTrait, Order, Query};
use store::node::change::Column;
use store::stored::{Cell, Stored};

impl Walls {
    /// At most `wanted` nodes `member` has joined or left in the wall `by` serves, the reverse of a node's members, in the order of the
    /// nodes' ids from `since` on: for each node, the last change of its (node, member), whose step says whether the member stands in the
    /// node now. A member's changes of one node are read latest first, so the first row of a node is its last change, and the read goes on
    /// past a node once it has that row, however often the member joined and left it.
    ///
    /// # Errors
    /// `ValueOutOfRange` when `wanted` does not fit a `u64`; the database's refusal and the refusal of a row whose tag fails.
    pub async fn member_of(&self, by: &Writer, member: &Member, since: AfterNode, wanted: usize) -> Result<Vec<Change<Read>>, Refusal> {
        let mut last: Vec<Change<Read>> = Vec::new();
        let mut since = since;
        while last.len() < wanted {
            let short = wanted.checked_sub(last.len()).ok_or(Refusal::ValueOutOfRange)?;
            let mut statement = Query::select();
            let _asked = statement.columns(Change::<Read>::columns()).from(Column::Table).and_where(Expr::col(Column::Reference(member.atom())).eq(Cell::Id(member.id()).value()));
            match since {
                AfterNode::First => {}
                AfterNode::Past(node) => {
                    let _past = statement.and_where(Expr::col(Column::Node).gt(Cell::Id(node).value()));
                }
            }
            let _ordered = statement
                .order_by(Column::Node, Order::Asc)
                .order_by(Column::Sequence, Order::Desc)
                .limit(u64::try_from(short).map_err(|_beyond| Refusal::ValueOutOfRange)?);
            let rows: Vec<Change<Read>> = self.select_open::<Change<Read>>(by.wall(), Prepared::select(&statement)?.of_wall::<Change<Read>>(by.wall())?).await?;
            let ended = rows.len() < short;
            for change in rows {
                if last.last().map(Change::node) != Some(change.node()) {
                    last.push(change);
                }
            }
            match last.last() {
                Some(held) if !ended => since = AfterNode::Past(held.node()),
                Some(_) | None => break,
            }
        }
        Ok(last)
    }
}
