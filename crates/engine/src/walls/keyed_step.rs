//! The read of one step of a keyed page.

use crate::refusal::Refusal;
use crate::store::Prepared;
use crate::walls::door::Walls;
use crate::writer::Writer;
use record::start::Start;
use store::keyed::page::{Page, Step};

impl Walls {
    /// The units one step of a keyed page reads, at most `wanted`, in the wall `by` serves (ADR 0004; founder-rulings.md#cell-and-scale):
    /// the store builds the statement (`Page::select`), and the engine adds the predicate of the wall and reads each row back as a
    /// `Start`, its tag checked under the wall's key, as it reads any row. A page whose wall is another reads nothing.
    ///
    /// # Errors
    /// As `select`.
    pub async fn keyed_step(&self, by: &Writer, page: &Page, step: &Step, wanted: u64) -> Result<Vec<Start<base::mark::Read>>, Refusal> {
        self.select_open::<Start<base::mark::Read>>(by.wall(), Prepared::select(&page.select(step, wanted))?.of_wall::<Start<base::mark::Read>>(by.wall())?).await
    }
}
