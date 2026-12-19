// expect: E0308 mismatched types
// Option D, "accept d" (founder-rulings.md#atoms-and-units: "A unit holds its id and time as private properties set once by
// the engine"; "calls take the unit, never a bare id"): a wall is founded by the engine or reopened from a recorded
// transaction of it; a bare id, here the wall's own id read from its writer, is not a program.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) -> Result<engine::writer::Writer, engine::refusal::Refusal> {
    walls.open(writer.wall(), engine::writer::Clock::System).await
}
