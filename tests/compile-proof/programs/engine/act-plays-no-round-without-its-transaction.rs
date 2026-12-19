// expect: E0061 this function takes 6 arguments but 5 arguments were supplied
// Decided 2026-11-13b: "the previous hash, this transaction, what changed". An action holds its act's transaction, set by
// its act from the transaction itself; an act begun with no transaction makes no action.
pub fn wrong(trigger: &trigger::Proven, entry: action::act::Entry<engine::cause::Cause>) -> Result<action::act::Act<engine::cause::Cause, engine::declaration::fact::CheckedFact>, action::refusal::Refusal> {
    action::act::Act::begin(
        trigger,
        Vec::new(),
        &[],
        engine::declaration::fact::CheckedFacts::None,
        entry,
    )
}
