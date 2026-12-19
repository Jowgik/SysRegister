// expect: compiles
// Beside the wrong program of this crate: the starts are made by `Start::held`, and the one place a unit that may not start is
// refused asks them whether every unit named may start.
pub fn right(read: Vec<record::start::Start<base::mark::Read>>, wall: base::id::Uuid, units: &[base::id::Uuid]) -> bool {
    use record::start::Start;
    match Start::held(wall, read) {
        Ok(starts) => starts.vacant(wall, units).is_ok(),
        Err(_refused) => false,
    }
}
