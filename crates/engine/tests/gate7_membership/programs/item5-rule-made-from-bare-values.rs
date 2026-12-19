// expect: E0308 arguments to this function are incorrect
// Item 5: a rule over a node is made of operands and an operator of the closed set, never of bare values.
pub fn wrong() -> Result<operators::rule::Rule, operators::refusal::Refusal> {
    operators::rule::Rule::declared(1, 2, 3)
}
