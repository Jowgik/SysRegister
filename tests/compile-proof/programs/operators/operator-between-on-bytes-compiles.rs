// expect: compiles
// Beside operator-between-on-a-flag.rs: bytes have an order, so `between` takes them.
pub fn right(value: &[u8], low: &[u8], high: &[u8]) -> operators::outcome::Outcome { operators::compare::Ordered::between(value, low, high) }
