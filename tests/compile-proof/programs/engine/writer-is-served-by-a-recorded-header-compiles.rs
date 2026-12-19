// expect: compiles
// Beside the wrong program: the writer of a wall is asked for by a recorded transaction of the wall, whose header the caller holds.
pub async fn right(walls: &engine::walls::Walls) {
    drop(walls.writer(loop {}).await);
}
