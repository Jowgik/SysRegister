// Seeded defect: a sealed struct that borrows a `Cell`, so it is neither Send nor Sync. The Send and Sync program must fail
// to compile, and the check refuse.
use std::cell::Cell;

#[derive(Debug)]
pub struct Shared<'a>(&'a Cell<u8>);

impl Shared<'_> {
    pub fn get(&self) -> u8 {
        self.0.get()
    }
}
