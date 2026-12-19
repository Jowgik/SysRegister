// expect: E0624 associated function `declare` is private
// A measure declaration row is made only through `Declarations::measure`, from the transaction's header, or read back from
// the store (founder-rulings.md#no-sql-and-strict-code): no caller names its wall, transaction or line.
pub fn wrong() -> Result<engine::declaration::measure::MeasureRow, engine::declaration::refusal::Refusal> {
    engine::declaration::measure::MeasureRow::declare(&[], &[], loop {}, loop {}, 1, loop {})
}
