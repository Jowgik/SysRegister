// expect: E0308 mismatched types
// A unit's start is begun with what it is born with, its sides and its kind (`Born`): a start begun with sides alone is not a program.
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, unit: base::id::Uuid, sides: record::value::Sides, holdings: &record::value::Holdings) {
    let _ = record::start::Start::begin(wall, tx, unit, sides, &mut record::line::Lines::begin(), &[], holdings);
}
