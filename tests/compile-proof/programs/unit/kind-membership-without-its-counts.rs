// expect: E0451 of struct `unit::membership::Membership` are private
// A node membership kind is a block design (design.md section 4, the Unit row: "the nodes it meets, each an exact count"): `Membership` has no public field, so no kind stands without its counts judged together by `Membership::designed`, and no pair rule is set but by `pairs_once`, which judges that the counts can hold it.
pub fn wrong() -> unit::membership::Membership {
    unit::membership::Membership { node_states: loop {}, member_states: loop {}, rules: loop {}, pairs: loop {}, duplicates: loop {}, direction: loop {}, state: loop {}, facts: loop {}, node_rules: loop {}, access: loop {}, member_kinds: loop {} }
}
