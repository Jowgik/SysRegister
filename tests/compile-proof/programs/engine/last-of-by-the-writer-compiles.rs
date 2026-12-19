// expect: compiles
// Beside the wrong program: where a wall's chain ends is read by the writer the engine gave for the wall.
pub async fn right(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.last_of(writer).await);
}
