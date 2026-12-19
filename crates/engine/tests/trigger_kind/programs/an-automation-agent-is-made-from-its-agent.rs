// expect: error: cannot construct `engine::command::Automation` with struct literal syntax due to private fields
// The automation agent a founding states is made by `Automation::new` from the agent's start, and holds the grants the founding states
// by `granting`: no caller pairs an agent with a default set of grants.
pub fn wrong(grants: Vec<(action::operation::Operation, engine::grant::Clauses)>) -> engine::command::Automation {
    engine::command::Automation { grants }
}
