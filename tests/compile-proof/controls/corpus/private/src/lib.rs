// Seeded defect: types not pub. No program outside the crate can name them.
#[derive(Debug)]
struct Amount(i64);

#[derive(Debug)]
pub(crate) struct Holding(u64);

pub fn units() -> i64 {
    Amount(1).0
}

pub fn node() -> u64 {
    Holding(1).0
}
