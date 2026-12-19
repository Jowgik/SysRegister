// Seeded defect: a sealed type holding an `Rc`, which is neither Send nor Sync. Its construct and omit programs hold; the
// program that holds it to Send and Sync must not compile, and the check refuse it.
use std::rc::Rc;

#[derive(Debug)]
pub struct Shared {
    count: Rc<u64>,
    node: u64,
}

impl Shared {
    pub fn count(&self) -> u64 {
        *self.count
    }

    pub fn node(&self) -> u64 {
        self.node
    }
}
