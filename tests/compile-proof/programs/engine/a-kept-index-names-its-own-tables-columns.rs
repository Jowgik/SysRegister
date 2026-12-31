// expect: E0308 mismatched types
// An index of a kept table names its columns by the kind's own column type, so an index on another table's column does not compile.
pub fn wrong() -> <engine::seeds::backup::BackupRow as store::kept::Kept>::Lookups {
    ([store::record::start::StartColumn::Unit],)
}
