// expect: E0451 of struct `unit::membership::Membership` are private
// Item 1: a node kind holds its state attribute and its declared facts in private fields: no kind stands without `Stating::declared`.
pub fn wrong() -> unit::membership::Membership {
    unit::membership::Membership { node_states: loop {}, member_states: loop {}, rules: loop {}, pairs: loop {}, duplicates: loop {}, direction: loop {}, state: loop {}, facts: loop {}, node_rules: loop {}, access: loop {}, member_kinds: loop {} }
}
