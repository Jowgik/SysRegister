// expect: compiles
// Beside the wrong program: a version is made by its transaction, whose header gives its time.
pub fn right<C: transaction::outcome::Cause>(
    last: &record::state::Last,
    changes: &record::state::Changes,
    by: &transaction::Transaction<C>,
) -> Result<record::state::Version, record::refusal::Refusal> {
    let by = by.header();
    record::state::VersionRow::following(last, changes, by.wall(), by.id(), by.time())
}
