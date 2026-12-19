// expect: E0308 mismatched types
// A time guard is the operators' rule value (founder, 2026-11-17: "1. yes" to "Must state rules that depend on a time also hold before the timed act runs?"), never a closure of the kind's own: `Operation::timed` takes a `Rule`.
pub fn wrong(operation: unit::operations::Operation) -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    operation.timed(true)
}
