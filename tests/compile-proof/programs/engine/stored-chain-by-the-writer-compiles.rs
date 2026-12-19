// expect: compiles
// Beside the wrong programs: the engine gives the sealer the log it stored, a read of the wall's blocks, and holds nothing that writes a head.
pub async fn right(walls: &engine::walls::Walls, writer: &engine::writer::Writer) {
    drop(walls.stored_chain(writer).await);
}
