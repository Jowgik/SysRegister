// expect: E0308 mismatched types
// design.md E1 and E2: a caller names no wall. The wall to found is the engine's foundation, never a value a caller gives.
pub async fn wrong(walls: &engine::walls::Walls) -> Result<(engine::writer::Writer, engine::outcome::Outcome), engine::refusal::Refusal> {
    walls.found(0_u8, loop {}, loop {}).await
}
