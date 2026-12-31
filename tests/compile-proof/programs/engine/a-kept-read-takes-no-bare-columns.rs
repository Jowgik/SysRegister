// expect: E0308 mismatched types
// design.md E6 and founder-rulings.md#cell-and-scale, 2026-12-28 ("indexing is important, so build it now for all db."): a kept table is
// read by value only through an index its kind declares, so a read that names a column in place of an index does not compile.
pub async fn wrong(table: &engine::kept::Table<engine::seeds::backup::BackupRow>) -> Result<(), engine::refusal::Refusal> {
    drop(table.read(engine::seeds::backup::BackupColumn::At, [store::stored::Cell::Time(0)]).await?);
    Ok(())
}
