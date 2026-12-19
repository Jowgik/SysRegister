// expect: E0451 private
// design.md 4.5 and E7: an entry is made only by Entry::new, with the grant the act used; its fields are not written by a caller.
pub fn wrong<C>(used: action::node::Used) -> action::act::Entry<C> {
    action::act::Entry { called: action::operation::Called::NoSingleOne, level: action::operation::Level::Unit, used, trigger: loop {}, action: loop {} }
}
