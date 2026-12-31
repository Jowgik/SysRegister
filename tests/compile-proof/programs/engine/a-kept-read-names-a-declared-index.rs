// expect: E0308 mismatched types
// The backups declare one index, so a read that names a second, which their table does not hold, does not compile.
pub async fn wrong(table: &engine::kept::Table<engine::seeds::backup::BackupRow>) -> Result<(), engine::refusal::Refusal> {
    drop(table.read(store::kept::Second::Index, [store::stored::Cell::Time(0)]).await?);
    Ok(())
}
