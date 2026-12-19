// expect: error: cannot construct `engine::timed::Firing` with struct literal syntax due to private fields
// design.md 4.5 and E1: a fired act is the wall's automation agent's and names the act that caused it; a firing is made only by the
// kinds in force (`Timed`), from a cause, so no caller builds one without its cause.
pub fn wrong() -> engine::timed::Firing {
    engine::timed::Firing { number: 1 }
}
