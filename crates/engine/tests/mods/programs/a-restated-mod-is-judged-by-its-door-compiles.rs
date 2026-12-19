// expect: compiles
// The control: a mod stated after a unit's start is judged by the one door, from the kinds, the unit, the mod and the standing.
pub fn right(
    kinds: &engine::kind_rules::kinds::WallKinds,
    unit: base::id::Uuid,
    modded: &record::start::Modded,
    standing: &impl engine::kind_rules::act_plan::Standing,
) -> Result<engine::kind_rules::judge::Judged, engine::kind_rules::judge::Unmodded> {
    kinds.restated(unit, modded, standing)
}
