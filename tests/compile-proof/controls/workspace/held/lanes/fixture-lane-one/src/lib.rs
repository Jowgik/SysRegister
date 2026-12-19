// Correct case: sealed types of a design lane, outside crates/: a tuple struct, a braced struct and an enum.
#[derive(Debug)]
pub struct LaneAmount(i64);

#[derive(Debug)]
pub struct LaneHolding {
    node: u64,
    amount: LaneAmount,
}

#[derive(Debug)]
pub enum LaneSide {
    Debit,
    Credit(u8),
}

impl LaneAmount {
    pub fn minor_units(&self) -> i64 {
        self.0
    }
}

impl LaneHolding {
    pub fn node(&self) -> u64 {
        self.node
    }

    pub fn amount(&self) -> &LaneAmount {
        &self.amount
    }
}
