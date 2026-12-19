// expect: E0599 no associated function or constant named `parse` found for struct `Block` in the current scope
// A Block is made by the writer or taken from an intact chain; the store parses into Stored.
pub fn wrong() -> Result<seal::block::Block, seal::refusal::Refusal> { seal::block::Block::parse(loop {}, loop {}, loop {}, loop {}, loop {}) }
