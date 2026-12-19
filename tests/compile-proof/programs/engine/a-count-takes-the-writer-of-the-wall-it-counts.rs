// expect: E0061 takes 2 arguments but 1 argument was supplied
// Bars 6 and 8 (design/core-rules.md): a count outside the engine covers the wall of the writer it is given; a count with
// no writer, which would count every wall's rows, is not a program.
pub async fn wrong(walls: &engine::walls::Walls, read: &engine::read::Read) {
    drop(walls.count::<record::start::Start>(read).await);
}
