// expect: compiles
// Beside a-kind-sums-no-legs-of-its-own.rs: a kind says which measures it holds, and the judge reads that.
use engine::kind_rules::kinds::{HeldKind, HeldValue};
pub fn right(held: &engine::kind_rules::kinds::Held, measure: base::id::Uuid) -> bool {
    held.leg_in(measure).is_ok()
}
