// expect: E0451 of struct `unit::membership::Membership` are private
// A node membership kind has no public field, so no kind stands without a rule for each pair of states: only `Stating::declared` makes it, and it refuses a pair with none (JG1241).
pub fn wrong() -> unit::membership::Membership {
    unit::membership::Membership { node_states: loop {}, member_states: loop {}, rules: loop {}, pairs: loop {}, duplicates: loop {}, direction: loop {}, state: loop {}, facts: loop {}, node_rules: loop {}, access: loop {}, member_kinds: loop {} }
}
