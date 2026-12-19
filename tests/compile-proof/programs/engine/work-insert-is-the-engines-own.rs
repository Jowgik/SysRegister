// expect: E0624 method `insert` is private
// The founder, 2026-11-13: "you use atoms to build kinds, kinds to block and block to module. no handwritten path." A row is
// written only by the act, through the wall's writer; a caller holding the engine's database transaction and sending a row of
// its own through it is not a program.
pub async fn wrong(work: &mut engine::store::Work) -> Result<(), engine::refusal::Refusal> {
    work.insert(loop {}).await
}
