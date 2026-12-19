// expect: compiles
// Beside the two above: the kind names the attribute of its node's state, declares a fact and is judged by `declared`, which has `describes` and `state`.
use unit::records::Describes;
pub fn right(state: base::id::Uuid, label: base::id::Uuid) -> Result<(base::id::Uuid, Result<(), unit::refusal::Refusal>), unit::refusal::Refusal> {
    let kind = unit::membership::Membership::stating(state, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], unit::membership::Direction::Flat)?
        .fact(label, unit::records::Sensitivity::NotSensitive)?
        .rule("open", "a", unit::membership::Count::any(), unit::membership::Count::any())?
        .declared()?;
    Ok((kind.state(), kind.describes(&[])))
}
