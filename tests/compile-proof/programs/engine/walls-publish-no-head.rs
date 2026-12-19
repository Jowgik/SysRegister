// expect: E0599 no method named `publish`
// The engine verifies against a signed head and never publishes one: no method of the walls writes a head anywhere.
pub async fn wrong(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.publish(writer).await);
}
