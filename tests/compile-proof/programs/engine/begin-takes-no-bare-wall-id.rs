// expect: E0624 method `begin` is private
// Option D (founder-rulings.md#atoms-and-units: "calls take the unit, never a bare id"): a wall's database transaction is begun
// by the engine alone (`Walls::begin` is pub(crate)); a caller outside it, with the wall's own id read from its writer or
// any other, is not a program.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.begin(writer.wall()).await);
}
