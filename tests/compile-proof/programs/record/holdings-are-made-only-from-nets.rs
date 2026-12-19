// expect: E0451 of struct `Holdings` are private
// A holding row exists only if a path made it: `Holdings` has no public fields, so no row is put into one by hand.
pub fn wrong() -> record::value::Holdings {
    record::value::Holdings { wall: loop {}, tx: loop {}, by_unit: loop {} }
}
