// Seeded defect: a prototype's type with every field public. The corpus program that builds it must compile, and the
// check refuse.
#[derive(Debug)]
pub struct ProtoHolding {
    pub node: u64,
    pub amount: i64,
}
