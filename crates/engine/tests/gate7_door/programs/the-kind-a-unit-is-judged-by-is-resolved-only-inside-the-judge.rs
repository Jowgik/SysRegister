// expect: E0624 method `resolved` is private
// The kind a unit is judged by is resolved inside the judge alone, through `Pin::modding`; no caller resolves it around the door.
pub fn read(kinds: &engine::kind_rules::kinds::WallKinds, pin: &engine::kind_rules::act_plan::Under) -> bool {
    kinds.resolved(pin).is_ok()
}
