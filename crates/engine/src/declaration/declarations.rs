//! The rows one transaction declares and ends.

use super::end::Ending;
use super::fact::{FactDeclarationRow, FactEndRow};
use super::measure::{MeasureEndRow, MeasureRow};
use base::id::Uuid;
use record::line;
use std::collections::BTreeMap;
use transaction::Header;

/// The rows one transaction declares and ends (founder-rulings.md#no-sql-and-strict-code: "no direct row write. go through
/// engine"): made only by `by` from the transaction's header, so the wall and the transaction are the header's own, and grown
/// only by its checked calls, which number each row's line (`fact` and `measure` in their kinds, `Endable::end`). No caller
/// names a wall, a transaction or a line, and no end is made of a declaration that does not stand. Each kind of row is keyed by
/// what it stands for (a fact declaration by its attribute, a measure declaration by its measure, an end by the declaration it
/// ends), so a second one of the same is refused by one keyed read, never by a scan of the rows made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declarations {
    pub(super) wall: Uuid,
    pub(super) tx: Uuid,
    pub(super) facts: BTreeMap<Uuid, FactDeclarationRow>,
    pub(super) measures: BTreeMap<Uuid, MeasureRow>,
    pub(super) fact_ends: BTreeMap<Ending, FactEndRow>,
    pub(super) measure_ends: BTreeMap<Ending, MeasureEndRow>,
    pub(super) fact_line: i64,
    pub(super) measure_line: i64,
    pub(super) end_line: i64,
}

impl Declarations {
    /// The rows the transaction `by` declares and ends: none yet.
    #[must_use]
    pub const fn by(by: &Header<crate::cause::Cause, base::mark::Lent>) -> Self {
        Self {
            wall: by.wall(),
            tx: by.id(),
            facts: BTreeMap::new(),
            measures: BTreeMap::new(),
            fact_ends: BTreeMap::new(),
            measure_ends: BTreeMap::new(),
            fact_line: line::FIRST,
            measure_line: line::FIRST,
            end_line: line::FIRST,
        }
    }
}
