// expect: E0451 are private
// Every actor that signs an act is one kind (founder, 2026-11-18: "1. every actor"): `Agent` has no public field, so no agent kind stands outside its crate without the marks its maker judges.
pub fn wrong() -> unit::agent::Agent {
    unit::agent::Agent { facets: loop {}, access: loop {} }
}
