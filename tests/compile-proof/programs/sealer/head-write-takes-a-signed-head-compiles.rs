// expect: compiles
// Beside head-write-takes-no-unsigned-head.rs: the same write, with the head signed by the sealer.
pub async fn right(store: &mut sealer::s3::S3Heads, sealer: &sealer::signing::Sealer, head: &seal::head::Head) -> Result<(), seal::refusal::Refusal> {
    sealer::store::HeadWriter::write_head(store, sealer.sign(head)?).await
}
