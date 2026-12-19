// expect: E0308 mismatched types
// A block whose head is the head of its fields is still one block, not a verified chain: the tip is resumed from a chain.
pub fn wrong(block: &seal::block::Block) -> seal::tip::Tip { seal::tip::Tip::after(block) }
