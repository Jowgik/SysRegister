// Seeded defect: the constructor made public. The corpus program that builds it must compile, and the check refuse.
#[derive(Debug)]
pub struct Amount(pub i64);
