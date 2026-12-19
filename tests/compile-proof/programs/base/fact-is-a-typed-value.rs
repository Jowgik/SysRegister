// expect: compiles
// Beside the wrong programs of this crate: a fact value of a kind that stays, a yes or no.
pub fn right(flag: bool) -> base::fact::FactValue { base::fact::FactValue::yes_no(flag) }
