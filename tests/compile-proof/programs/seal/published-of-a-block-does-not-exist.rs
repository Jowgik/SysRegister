// expect: E0599 no associated function or constant named `of` found for struct `Published` in the current scope
// A block the writer made is not a publication: only a signed head is.
pub fn wrong(block: &seal::block::Block) -> seal::publish::Published { seal::publish::Published::of(block) }
