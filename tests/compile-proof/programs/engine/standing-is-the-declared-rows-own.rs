// expect: compiles
// Which declarations stand is a method of the declared row's `Endable` (audit O10), read from the row's own trait with the ends keyed
// by the declaration each names.
pub fn right(
    wall: base::id::Uuid,
    declared: Vec<engine::declaration::measure::MeasureRow<base::mark::Read>>,
    ended: &std::collections::BTreeMap<engine::declaration::end::Ending, engine::declaration::measure::MeasureEndRow<base::mark::Read>>,
) -> Result<std::collections::BTreeMap<base::id::Uuid, engine::declaration::measure::MeasureRow<base::mark::Read>>, engine::declaration::refusal::Refusal> {
    <engine::declaration::measure::MeasureRow<base::mark::Read> as engine::declaration::end::Endable>::standing(wall, declared, ended)
}
