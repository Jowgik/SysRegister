// Control, must compile: the same facts made through the parsers.
fn main() -> Result<(), base::refusal::Refusal> {
    let held = base::decimal::Decimal::parse(1, 0)?;
    let _value = base::fact::FactValue::decimal(held.units(), 2)?;
    let _text = base::fact::FactValue::decimal_text("0.0825")?;
    Ok(())
}
