// expect: E0308 mismatched types
// A head is written to a store only as a `SignedHead` (design.md E5; design-gates.md gate 1): the write takes no `Head`, the unsigned claim of a wall, a number and a block's head, so no code path writes a head without a signature.
pub async fn wrong(store: &mut sealer::s3::S3Heads, head: seal::head::Head) -> Result<(), seal::refusal::Refusal> {
    sealer::store::HeadWriter::write_head(store, head).await
}
