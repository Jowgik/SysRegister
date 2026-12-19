// expect: E0063 missing field `facts`
// expect: E0451 of struct `unit::operations::Step` are private
// A step is made by `Step::start`, `join` or `path`, each naming where every part comes from; no step is a bare primitive.
// A step carries every part it needs: a Start names its unit, its kind and each fact; a part left out is no step.
pub fn wrong() -> unit::operations::Bound {
    unit::operations::Bound::Start { unit: String::from("sale"), kind: String::from("sale unit") }
}
