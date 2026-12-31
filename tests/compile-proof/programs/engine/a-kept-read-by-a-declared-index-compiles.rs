// expect: compiles
// Beside the wrong programs: a kept table is read by value through an index its kind declares, named by its place, with one value for
// each of its columns, or whole.
pub async fn right(table: &engine::kept::Table<engine::seeds::backup::BackupRow>, product: base::id::Uuid) -> Result<(), engine::refusal::Refusal> {
    drop(table.read(store::kept::First::Index, [store::stored::Cell::Id(product)]).await?);
    drop(table.every().await?);
    Ok(())
}
