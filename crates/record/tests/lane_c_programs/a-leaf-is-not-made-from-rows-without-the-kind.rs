// expect: E0308 mismatched types
// A stored version's rows are `Stored`, no `Changes`, until the kind its unit's start row holds is given: a leaf made from them
// without the kind does not compile (design.md 4.7).
pub fn wrong(
    row: &record::state::VersionRow<base::mark::Read>,
    stored: &record::state::Stored<base::mark::Read>,
) -> Result<record::state::VersionRow<base::mark::Read>, record::refusal::Refusal> {
    row.rebuilt(&record::state::Last::Never, stored)
}
