// expect: E0624 method `select_open` is private
// Bars 6 and 8 (design/core-rules.md): the read with no wall predicate is the engine's own, reached only through the
// wall-scoped select; no program outside the engine calls it.
pub async fn wrong(walls: &engine::walls::Walls, select: engine::store::Prepared) {
    drop(walls.select_open::<record::start::Start>(select).await);
}
