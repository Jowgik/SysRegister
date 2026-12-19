// expect: compiles
// Beside the wrong program: a stored row becomes an action only by `assemble`, with its facts, held to its leaf.
pub fn right(row: action::Row, facts: Vec<base::fact::Fact>) -> Result<action::Action, action::refusal::Refusal> {
    row.assemble(facts)
}
