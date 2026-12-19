// expect: E0308 mismatched types
// Option D (founder-rulings.md#atoms-and-units: "calls take the unit, never a bare id"): the writer of a wall is asked for by a
// recorded transaction of the wall; a bare id, here the wall's own id read from its writer, is not a program.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.writer(writer.wall()).await);
}
