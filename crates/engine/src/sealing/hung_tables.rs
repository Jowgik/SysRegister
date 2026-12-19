//! The sealed tables whose rows hang on a key.

use super::hangs::Hangs;
use super::reached::Reached;
// The row types `each_covered!` and `each_uncovered!` name, as the seal's list of them does.
use crate::declaration::fact::{FactDeclarationRow, FactEndRow};
use crate::declaration::measure::{MeasureEndRow, MeasureRow};
use crate::recorded::row::CommandRow;
use crate::repeat::RepeatRow;
use base::mark::Read;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use seal::table::Table as SealTable;
use store::stored::{Keep, Reaches};
use transaction::Header;
use transaction::path::Row;
use trigger::key::{KeyEndRow, KeyRow};

impl Reached {
    /// The sealed tables whose rows hang on a key of `self` and whose cells the writer keeps (`Keep::Cells`): read from the hung
    /// row types' own reach, so no second list of them exists.
    pub(crate) fn kept(&self) -> Vec<SealTable> {
        let mut tables = Vec::new();
        macro_rules! kept_of {
            ($row:ty) => {
                if <$row as Hangs>::REACHED == *self &&<$row as Reaches>::REACH.keep() == Keep::Cells {
                    tables.push(<$row as Hangs>::sealed());
                }
            };
        }
        each_uncovered!(kept_of);
        each_covered!(kept_of);
        tables
    }

    /// The sealed tables whose rows hang on a key of `self` and whose leaves the writer makes (`Cover::Leaf`).
    pub(crate) fn covered(&self) -> Vec<SealTable> {
        let mut tables = Vec::new();
        macro_rules! covered_of {
            ($row:ty) => {
                if <$row as Hangs>::REACHED == *self {
                    tables.push(<$row as Hangs>::sealed());
                }
            };
        }
        each_covered!(covered_of);
        tables
    }
}
