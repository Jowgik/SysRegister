// expect: compiles
// The units and nodes that block a move are asked of the wall's writer, in the order of their ids, as a list of ids.
pub async fn right(writer: &engine::writer::Writer, carried: engine::kind_rules::carried::Carried, tx: base::id::Uuid, time: i64) -> Result<Vec<base::id::Uuid>, engine::refusal::Refusal> {
    writer.blocking(carried, tx, time).await
}
