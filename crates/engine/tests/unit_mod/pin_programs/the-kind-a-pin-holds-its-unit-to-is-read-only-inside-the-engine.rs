// expect: E0624 method `resolved` is private
// The kind a modded unit is held to is read by the plan and the judge inside the engine alone; no caller reaches it around them.
pub fn read(kinds: &engine::kind_rules::kinds::WallKinds, pin: &engine::kind_rules::act_plan::Under) -> bool {
    kinds.resolved(pin).is_ok()
}
