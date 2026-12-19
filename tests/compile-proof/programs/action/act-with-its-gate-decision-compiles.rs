// expect: compiles
// Beside the wrong program: an entry holds what the act called, the level it entered by, the grant it used, and the kinds its trigger and its action are realized under.
pub fn right<C>(used: action::node::Used, trigger: record::start::Under, action: record::start::Under) -> action::act::Entry<C> {
    action::act::Entry::new(action::operation::Called::NoSingleOne, action::operation::Level::Unit, used, trigger, action)
}
