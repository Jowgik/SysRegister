// expect: compiles
// Beside the wrong programs: a read and a count outside the engine are given the writer of the wall they cover and a typed read of
// one unit's table, whose conditions are over that table's own columns.
pub async fn right(walls: &engine::walls::Walls, writer: &engine::writer::Writer) -> Result<(), engine::refusal::Refusal> {
    let read = engine::read::Read::<record::start::Start<base::mark::Read>>::of()?;
    let read = read.equals(store::record::start::StartColumn::Unit, store::stored::Cell::Int(1));
    drop(walls.select::<record::start::Start<base::mark::Read>>(writer, &read).await?);
    let _count = walls.count::<record::start::Start<base::mark::Read>>(writer, &read).await?;
    Ok(())
}
