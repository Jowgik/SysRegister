// expect: E0451 of struct `unit::agent::Agent` are private
// Every actor that signs an act is one kind (founder, 2026-11-18: "1. every actor"), and its state is one of its parts: `Agent` has no public field, so no agent kind stands outside its crate without the state, the first state and the marks its maker judges.
pub fn wrong() -> unit::agent::Agent {
    unit::agent::Agent { attributes: loop {}, state: loop {}, first: loop {}, steps: loop {}, rules: loop {} }
}
