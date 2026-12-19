// expect: E0061 takes 2 arguments but 1 argument was supplied
// Bars 6 and 8 (design/core-rules.md, isolation and connected): a read outside the engine covers one wall, the wall of the
// writer it is given; a select with no writer, which would read every wall's rows, is not a program.
pub async fn wrong(walls: &engine::walls::Walls, read: &engine::read::Read) {
    drop(walls.select::<record::start::Start>(read).await);
}
