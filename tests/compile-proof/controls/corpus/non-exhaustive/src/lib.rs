// Seeded defect: the enum opened to a catch-all. A match of every variant no longer compiles outside the crate.
#[derive(Debug)]
#[non_exhaustive]
pub enum Side {
    Debit,
    Credit,
}
