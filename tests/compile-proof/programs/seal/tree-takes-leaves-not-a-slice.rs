// expect: E0308 mismatched types
// A tree is built over leaves that are one or more; a slice that can be empty is not given.
pub fn wrong() -> Result<seal::tree::Tree, seal::refusal::Refusal> { seal::tree::Tree::build(&[]) }
