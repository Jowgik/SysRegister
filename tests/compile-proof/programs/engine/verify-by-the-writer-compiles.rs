// expect: compiles
// Beside the wrong program: a wall's seal is verified by the writer the engine gave for the wall.
pub async fn right(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.verify(writer, loop {}).await);
}
