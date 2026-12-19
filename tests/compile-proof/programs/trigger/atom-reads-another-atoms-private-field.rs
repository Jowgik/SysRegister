// expect: E0616 field `facts` of struct `Proven` is private
// The fields of an atom are private to its module (founder-rulings.md#atoms-and-units, "Do C."): code outside the trigger's module,
// another atom's included, cannot read its facts field; it asks the trigger.
pub fn wrong(trigger: &trigger::Proven) -> usize {
    trigger.facts.len()
}
