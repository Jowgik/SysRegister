// expect: compiles
// Beside the two above: a count is made by at least, at most, between or any, and judged by `holds`.
pub fn right() -> Result<bool, unit::refusal::Refusal> {
    let count = unit::membership::Count::between(1, 2)?;
    Ok(count.holds(2) && unit::membership::Count::any().holds(9) && unit::membership::Count::at_least(1).inside(&unit::membership::Count::any()))
}
