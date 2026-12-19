// Correct case beside the defect: a sealed type under crates/.
#[derive(Debug)]
pub struct CoreAmount(i64);

impl CoreAmount {
    pub fn minor_units(&self) -> i64 {
        self.0
    }
}
