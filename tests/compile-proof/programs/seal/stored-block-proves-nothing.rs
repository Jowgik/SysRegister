// expect: E0599 no method named `proves`
// A leaf is proved only against a block whose head is the head of its fields, never against one as the store gives it.
pub fn wrong(block: &seal::block::Stored) -> Result<(), seal::refusal::Refusal> { block.proves(&loop {}, loop {}, &loop {}) }
