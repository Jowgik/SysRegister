// expect: compiles
// Beside the wrong program: the stored rows are read against their stored version.
pub fn right(
    version: &record::state::VersionRow,
    changes: Vec<record::state::Change>,
) -> Result<record::state::Stored, record::refusal::Refusal> {
    version.changes(changes)
}
