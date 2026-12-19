// expect: E0451 fields `operation`, `target`, `stated` and `sources` of struct `Call` are private
// A call holds its sources whole and is made only by `Call::new`, which refuses an empty set and a parameter sourced twice.
pub fn wrong() -> unit::triggers::Call {
    unit::triggers::Call { operation: loop {}, target: loop {}, stated: loop {}, sources: loop {} }
}
