// expect: compiles
// Beside the wrong program of this crate that names the transaction: the record names its own items.
pub fn right(effect: record::effect::Effect) -> record::effect::Effect {
    effect
}
