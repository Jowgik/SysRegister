// expect: E0599 no associated function or constant named `parse` found for struct `Published` in the current scope
// A Published is made only by SignedHead::published, which checks the sealer's signature: no raw values make one.
pub fn wrong() -> Result<seal::publish::Published, seal::refusal::Refusal> { seal::publish::Published::parse(loop {}, 1, &[0_u8; 32]) }
