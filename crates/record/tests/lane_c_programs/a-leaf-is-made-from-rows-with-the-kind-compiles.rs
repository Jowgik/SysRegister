// expect: compiles
pub fn right(
    row: &record::state::VersionRow<base::mark::Read>,
    stored: record::state::Stored<base::mark::Read>,
    under: &record::start::Under,
) -> Result<record::state::VersionRow<base::mark::Read>, record::refusal::Refusal> {
    row.rebuilt(&record::state::Last::Never, &stored.under(under))
}
