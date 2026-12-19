// expect: compiles
// Beside the wrong programs: the starts, the paths and an effect each answer for themselves.
pub fn right(
    starts: &record::start::Standing,
    paths: &[record::path::Path],
    effect: record::effect::Effect,
    wall: base::id::Uuid,
    unit: base::id::Uuid,
) -> bool {
    use transaction::{Paths, Required};
    starts.found(wall, unit).is_ok() && starts.vacant(wall, &[unit]).is_ok() && paths.effect().is_ok() && effect.required().is_ok()
}
