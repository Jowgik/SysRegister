// expect: E0616 field `guards` of struct `unit::operations::Operation` is private
// design.md 4.3: a time guard is held in the operation kind and judged by `Operation::guarded`; its list is private, so no caller
// reads, empties or reorders the guards of a kind it holds.
pub fn wrong(operation: &mut unit::operations::Operation) {
    operation.guards.clear();
}
