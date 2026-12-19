// expect: compiles
// Beside kind-version-without-its-shelf.rs: a version is made by the shelf of its wall, which numbers it.
pub fn right(shelf: &unit::shelf::Shelf<unit::transactions::Transaction>, body: unit::transactions::Transaction) -> Result<i64, unit::refusal::Refusal> {
    let (_shelf, version) = shelf.declared("a kind", body)?;
    Ok(version.version())
}
