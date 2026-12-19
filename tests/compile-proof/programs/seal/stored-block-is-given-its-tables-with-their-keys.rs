// expect: E0308 mismatched types
// An entry holds a count and a root and no table: the table is the key it is held under, so a block is given pairs.
pub fn wrong() -> Result<seal::block::Stored, seal::refusal::Refusal> {
    seal::block::Stored::parse(loop {}, loop {}, loop {}, loop {}, Vec::<seal::block::Entry>::new(), loop {})
}
