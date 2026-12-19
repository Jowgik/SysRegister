// Correct case: every type sealed. Its corpus must hold.
pub mod inner;

#[derive(Debug)]
pub struct Amount(i64);

#[derive(Debug)]
pub struct Holding {
    node: u64,
    amount: Amount,
}

#[derive(Debug)]
pub enum Side {
    Debit,
    Credit(u8),
    Moved { by: u8 },
}

impl Amount {
    pub fn minor_units(&self) -> i64 {
        self.0
    }
}

impl Holding {
    pub fn node(&self) -> u64 {
        self.node
    }

    pub fn amount(&self) -> &Amount {
        &self.amount
    }
}
