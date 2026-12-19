// expect: compiles
// Beside the wrong program: an engine connected with its anchor.
pub async fn right(url: &str, anchor: engine::walls::Anchor) -> Result<engine::walls::Walls, engine::refusal::Refusal> {
    engine::walls::Walls::connect(url, 4, loop {}, anchor).await
}
