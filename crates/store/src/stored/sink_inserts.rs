//! Takes each row put as its insert.

use crate::stored::insert::Insert;
use crate::stored::lends::Lends;
use crate::stored::sink::Sink;
use base::refusal::Refusal;

/// The inserts of the rows, in the order they are put: what `rows` of each write set returns.
impl Sink for Vec<Insert> {
    type Refusal = Refusal;

    fn put<S: Lends>(&mut self, row: &S) -> Result<(), Refusal> {
        self.push(row.insert()?);
        Ok(())
    }
}
