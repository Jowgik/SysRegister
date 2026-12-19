// expect: E0061 this function takes 3 arguments but 2 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": a trigger is written under the kind and version it is
// realized under (`record::start::Under`), so a trigger of no kind is not a program.
pub fn wrong(proven: trigger::Proven, transaction: base::id::Uuid) -> Result<trigger::Trigger, trigger::refusal::Refusal> {
    trigger::Trigger::written(proven, transaction)
}
