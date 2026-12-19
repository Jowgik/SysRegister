// expect: E0624 is private
// A membership has no maker outside the act: `Draft::join` is reachable inside the crate only.
pub fn wrong() -> node::change::Draft {
    node::change::Draft::join(loop {}, loop {})
}
