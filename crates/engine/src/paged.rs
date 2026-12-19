//! A wall's acts read a page at a time (founder, 2026-12-17: "think what happens when we have 1000 users and orgs. it will become
//! bloated"): the seal's blocks of the wall, newest first, by the blocks' primary key (wall, sequence), at most a given number, below a
//! given sequence. The statement is built here with sea-query and read through the engine's one select (`Walls::select_open`), held to
//! the wall `by` serves and each row's tag checked (design.md E4, E6), so a page reads its own rows and a wall of many acts costs no
//! more than a wall of few.

use crate::refusal::Refusal;
use crate::sealing::{BlockColumn, BlockRow};
use crate::store::Prepared;
use crate::walls::Walls;
use crate::writer::Writer;
use base::mark::Read;
use sea_query::{Expr, ExprTrait, Order, Query};
use store::stored::{Cell, Stored};

/// Where a page of blocks starts: at the wall's newest block, or below a block's sequence a page before it ended on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    /// The newest block of the wall.
    Newest,
    /// The blocks whose sequence is below this one.
    Below(i64),
}

impl Walls {
    /// At most `wanted` blocks of the wall `by` serves, newest first, from `since` on: one statement the blocks' primary key answers.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a block's tag is not its row's; the seal's refusal of a block it cannot read.
    pub async fn blocks_page(&self, by: &Writer, since: Since, wanted: u64) -> Result<Vec<BlockRow<Read>>, Refusal> {
        let mut statement = Query::select();
        let _columns = statement.columns(BlockRow::<Read>::columns()).from(BlockColumn::Table);
        match since {
            Since::Newest => {}
            Since::Below(sequence) => {
                let _below = statement.and_where(Expr::col(BlockColumn::Sequence).lt(Cell::Int(sequence).value()));
            }
        }
        let _ordered = statement.order_by(BlockColumn::Sequence, Order::Desc).limit(wanted);
        self.select_open::<BlockRow<Read>>(by.wall(), Prepared::select(&statement)?.of_wall::<BlockRow<Read>>(by.wall())?).await
    }
}
