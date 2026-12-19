// expect: compiles
// Beside a-start-is-begun-with-its-kind.rs: the same start begun with its sides and its kind.
pub fn right(wall: base::id::Uuid, tx: base::id::Uuid, unit: base::id::Uuid, born: record::start::Born, holdings: &record::value::Holdings) {
    let _ = record::start::Start::begin(wall, tx, unit, born, &mut record::line::Lines::begin(), &[], holdings);
}
