// Must not compile: the Decimal variant of a fact value is non_exhaustive, so outside base it is made only by FactValue::decimal (E0603).
fn main() -> Result<(), base::refusal::Refusal> {
    let held = base::decimal::Decimal::parse(1, 0)?;
    let _value = base::fact::FactValue::Decimal(held);
    Ok(())
}
