// expect: compiles
// founder, 2026-11-20: "no runtime. all must be typed.": the control of `a-start-of-a-transaction-kind-version-is-no-start`: of the two kind
// versions a wall holds, the entity version gives a start (its kind, its version and its two sides are the version's) and the transaction
// kind version is the one no start is made from.
pub fn right(entity: &unit::shelf::Version<unit::records::Entity>, _transaction: &unit::shelf::Version<unit::transactions::Transaction>) -> Result<engine::command::Starting, record::refusal::Refusal> {
    engine::command::Starting::of_version(entity)
}
