// expect: E0308 mismatched types
// A block as the store holds it is unchecked: a writer cannot resume its tip from it, only from a chain found intact.
pub fn wrong(block: &seal::block::Stored) -> seal::tip::Tip { seal::tip::Tip::after(block) }
