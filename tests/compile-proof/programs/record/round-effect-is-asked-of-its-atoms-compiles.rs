// expect: compiles
// An act's effect before any fact is read is `Effect::of_round`, asked of its starts, its declarations and its paths together
// (audit O4); the engine sums none of them. A path whose nets are zero changes nothing (design.md, section 5).
pub fn right(
    starts: &[record::start::Start],
    declared: record::effect::Effect,
    paths: &[record::path::Path],
) -> bool {
    record::effect::Effect::of_round(starts, declared, paths).is_ok()
}
