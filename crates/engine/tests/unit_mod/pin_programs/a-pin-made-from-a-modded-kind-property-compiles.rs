// expect: compiles
// The good case beside the two refused programs: a pin made from a modded kind property by its one constructor.
pub fn made() -> Result<engine::kind_rules::act_plan::Under, record::refusal::Refusal> {
    let under = record::start::Under::modded("listing", 1, record::start::Modded::of(2, b"open")?)?;
    Ok(under)
}
