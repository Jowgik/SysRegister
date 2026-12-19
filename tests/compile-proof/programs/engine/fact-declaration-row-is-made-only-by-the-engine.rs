// expect: E0624 associated function `declare` is private
// A fact declaration row is made only through `Declarations::fact`, from the transaction's header, or read back from the store
// (founder-rulings.md#no-sql-and-strict-code, "no direct row write. go through engine"): no caller names its wall, transaction or line.
pub fn wrong() -> Result<engine::declaration::fact::FactDeclarationRow, engine::declaration::refusal::FactRefusal> {
    engine::declaration::fact::FactDeclarationRow::declare(&[], &[], loop {}, loop {}, 1, loop {})
}
