// expect: E0308 mismatched types
// Option D (founder-rulings.md#atoms-and-units: "calls take the unit, never a bare id"): a wall's seal is verified by the
// writer the engine gave for the wall; a bare id where the writer belongs, here the wall's own id read from its writer, is
// not a program.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.verify(writer.wall(), loop {}).await);
}
