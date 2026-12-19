// expect: E0451 are private
// An entity accumulates facts, a state and its steps, and the measures it declares (founder, 2026-11-17: "they accumulate properties from below too.", "one record makes more sense"): `Entity` has no public field, so no entity stands outside its crate without the parts its makers judge together.
pub fn wrong() -> unit::records::Entity {
    unit::records::Entity { facets: loop {}, value: loop {}, access: loop {} }
}
