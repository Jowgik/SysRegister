// Seeded defect: a lane's type with a raw constructor (its field made public). The corpus program that builds it must
// compile, and the check refuse.
#[derive(Debug)]
pub struct LaneAmount(pub i64);
