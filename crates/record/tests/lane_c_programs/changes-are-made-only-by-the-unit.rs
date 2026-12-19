// expect: E0451 of struct `record::state::Changes` are private
// `Changes` holds the kind of its unit in a private field: no caller makes rows of a version outside `Changes::of`, a start or `Stored::under`.
pub fn wrong(wall: base::id::Uuid, under: record::start::Under) -> record::state::Changes {
    record::state::Changes { wall, unit: wall, tx: wall, under, changes: Vec::new() }
}
