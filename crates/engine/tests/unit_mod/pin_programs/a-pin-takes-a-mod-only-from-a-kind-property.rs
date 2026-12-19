// expect: E0451 private
// A pin has private fields: the mod it carries is read from a unit's kind property, never set beside a name by hand.
pub fn made() -> engine::kind_rules::act_plan::Under {
    engine::kind_rules::act_plan::Under { pinned: loop {}, modding: loop {} }
}
