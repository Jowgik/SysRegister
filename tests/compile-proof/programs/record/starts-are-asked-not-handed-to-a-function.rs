// expect: E0599 no associated function or constant named `found` found for struct `record::start::Start<M>` in the current scope
// Which unit of a list of starts has a start is asked of the starts themselves (`Starts`, audit O16), never of a function
// a caller hands the list to.
pub fn wrong(starts: &[record::start::Start], wall: base::id::Uuid, unit: base::id::Uuid) -> bool {
    record::start::Start::found(starts, wall, unit).is_ok()
}
