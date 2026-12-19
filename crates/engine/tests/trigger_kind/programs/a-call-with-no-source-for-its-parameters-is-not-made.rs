// expect: E0061 this function takes 5 arguments but 4 arguments were supplied
// design.md 4.1 ("The caller supplies every amount") and founder, 2026-11-19: "yes. build it and run the bars": a call is made only with
// the sources of its parameters; one made with none is not a program. (Which parameters an operation kind declares is data the wall
// holds, so a source missing for one of them is refused when the kind is declared, not here.)
pub fn wrong() -> Result<unit::triggers::Call, unit::refusal::Refusal> {
    unit::triggers::Call::new("post salary", 1, base::id::issue(), "amount")
}
