// expect: E0624 is private
// A made block takes its head from the one formula inside the crate; no caller makes one with a head of its own.
pub fn wrong() -> Result<seal::block::Block, seal::refusal::Refusal> { seal::block::Block::made(loop {}, loop {}, loop {}, loop {}) }
