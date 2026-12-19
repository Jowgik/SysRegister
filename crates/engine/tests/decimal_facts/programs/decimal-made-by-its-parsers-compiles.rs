// expect: compiles
// The control: the same decimal and the same decimal fact, made through their parsers, compile.
pub fn right() -> Result<base::fact::FactValue, base::refusal::Refusal> {
    let held = base::decimal::Decimal::parse(145_012_345_678, 8)?;
    let _text = base::fact::FactValue::decimal_text("1450.12345678")?;
    base::fact::FactValue::decimal(held.units(), held.scale().digits())
}
