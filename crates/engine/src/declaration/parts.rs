//! The declared rows in the order they are written.

use super::declarations::Declarations;
use super::end::Declared;
use super::fact::{FactDeclarationRow, FactEndRow};
use super::measure::{MeasureEndRow, MeasureRow};
use std::collections::BTreeMap;

impl Declarations {
    /// The rows made, in the order the tables refer to one another: the fact declarations, the measure declarations, the
    /// ends of fact declarations and the ends of measure declarations, each kind's in the order of its lines, which is the order
    /// the transaction made them in.
    #[must_use]
    pub fn parts(&self) -> (Vec<&FactDeclarationRow>, Vec<&MeasureRow>, Vec<&FactEndRow>, Vec<&MeasureEndRow>) {
        // Every field named, with no rest pattern: a row kind added does not compile until it is given here.
        let Self { wall: _header_wall, tx: _header_tx, facts, measures, fact_ends, measure_ends, fact_line: _, measure_line: _, end_line: _ } = self;
        (Self::in_lines(facts, Declared::line), Self::in_lines(measures, Declared::line), Self::in_lines(fact_ends, FactEndRow::line), Self::in_lines(measure_ends, MeasureEndRow::line))
    }

    /// The rows of one kind in the order of their lines.
    fn in_lines<K, R>(rows: &BTreeMap<K, R>, line: impl Fn(&R) -> i64) -> Vec<&R> {
        let mut ordered: Vec<&R> = rows.values().collect();
        ordered.sort_by_key(|row| line(row));
        ordered
    }
}
