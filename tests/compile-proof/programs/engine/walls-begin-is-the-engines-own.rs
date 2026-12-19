// expect: E0624 method `begin` is private
// The founder, 2026-11-13: "you use atoms to build kinds, kinds to block and block to module. no handwritten path." Only the
// wall's writer begins a database transaction of its wall, inside the act; a caller that begins one is not a program.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.begin(writer).await);
}
