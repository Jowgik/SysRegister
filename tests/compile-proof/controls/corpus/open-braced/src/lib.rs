// Seeded defect: every field made public. The corpus program that builds it must compile, and the check refuse.
#[derive(Debug)]
pub struct Holding {
    pub node: u64,
    pub amount: i64,
}
