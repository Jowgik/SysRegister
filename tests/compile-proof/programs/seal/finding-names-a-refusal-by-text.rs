// expect: E0308 mismatched types
// Static typing (docs/design/rust-properties.md): a finding names the refusal a unit gave for a row it could not read as
// the refusal the engine fixes, its one closed enum of every refusal, so no text a caller writes is a finding's refusal.
pub fn wrong<R>(commit: i64, table: seal::table::Table) -> seal::verify::Finding<R> {
    seal::verify::Finding::RowRefused { commit, table, refusal: "JG100" }
}
