// expect: compiles
// Beside the wrong program: the engine issues the wall (a foundation), the caller makes the founding act from its id and gives
// the origin's public key, never its private key; the key and the founding act are written together.
pub async fn right(walls: &engine::walls::Walls) -> Result<(engine::writer::Writer, engine::outcome::Outcome), engine::refusal::Refusal> {
    let foundation = walls.foundation(engine::writer::Clock::System).await?;
    walls.found(foundation, loop {}, loop {}).await
}
