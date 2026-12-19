// expect: E0624 associated function `made` is private
// An end of a measure declaration is made only by `Endable::end`, of a declaration that stands, at the next line of the
// transaction's own header (founder-rulings.md#no-sql-and-strict-code): no caller makes one of any row.
pub fn wrong(
    made: &mut engine::declaration::Declarations,
    ending: &engine::declaration::end::Ending,
    declared: &[engine::declaration::measure::MeasureRow],
) -> Result<(), engine::declaration::refusal::Refusal> {
    engine::declaration::measure::MeasureEndRow::made(made, ending, declared, &[], &[])
}
