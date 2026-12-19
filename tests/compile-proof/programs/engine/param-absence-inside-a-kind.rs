// expect: E0308 mismatched types
// A bound value is present or its own stated absence (Param::Absent): an Option inside a kind is no program.
pub fn wrong() -> engine::bind::Param {
    engine::bind::Param::Flag(None)
}
