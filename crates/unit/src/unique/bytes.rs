//! A comparison as the bytes of a kind's body.

use crate::refusal::Refusal;
use crate::unique::comparison::{Comparison, ComparisonCase};
use crate::unique::fold_table::FoldTable;
use base::codec::{Put, Take};

impl Comparison {
    /// The comparison appended to `out`: its case number, and the table's when it ignores case.
    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        out.number(self.number());
        if let Self::IgnoringCase(table) = self {
            out.number(table.number());
        }
    }

    /// The comparison `put` wrote, read back by its case number and, for ignoring case, its table's.
    ///
    /// # Errors
    /// `ComparisonUnknown` for a case number or a table number no case has.
    pub(crate) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        Self::get_after(input.number()?, input)
    }

    /// The comparison whose case number is `number`, the number already read, and, for ignoring case, its table's.
    ///
    /// # Errors
    /// `ComparisonUnknown` for a case number or a table number no case has.
    pub(crate) fn get_after<'a, T: Take<'a>>(number: i64, input: &mut T) -> Result<Self, Refusal> {
        match ComparisonCase::from_number(number)? {
            ComparisonCase::Exact => Ok(Self::Exact),
            ComparisonCase::IgnoringCase => Ok(Self::IgnoringCase(FoldTable::from_number(input.number()?)?)),
        }
    }
}
