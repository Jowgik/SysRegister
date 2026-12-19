// expect: E0277 the trait bound `i64: Logical` is not satisfied
fn main() {
    let _outcome = operators::compare::Logical::implies(1_i64, 2_i64);
}
