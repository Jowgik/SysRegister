// expect: compiles
// Beside the wrong programs of Decided 2026-11-13c: a number with its least and most, a time with its earliest and latest,
// and a text with its length and its format are stated.
pub fn right() -> Result<[engine::declaration::fact::StatedLimits; 3], engine::declaration::refusal::FactRefusal> {
    Ok([
        engine::declaration::fact::StatedLimits::number(1, 100),
        engine::declaration::fact::StatedLimits::time(0, 10),
        engine::declaration::fact::StatedLimits::text(1, 10, engine::declaration::format::of([engine::declaration::fact::Class::Letter])?),
    ])
}
