// expect: E0061 this function takes 5 arguments but 2 arguments were supplied
// design.md 4.5: no act is exempt from the gate; an act is begun with its entry, which is made with the gate's decision and the kinds its trigger and action are realized under.
pub fn wrong<C>() -> action::act::Entry<C> {
    action::act::Entry::new(action::operation::Called::NoSingleOne, action::operation::Level::Unit)
}
