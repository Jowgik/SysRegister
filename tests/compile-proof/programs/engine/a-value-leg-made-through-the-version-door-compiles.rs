// expect: compiles
// The control of the value leg programs: the door takes the entity kind version of each unit, and `moving` yields the move. That an entity
// version declares the measure is the door's run-time refusal (JG1236), which no program text states.
pub fn right(
    from: &unit::shelf::Version<unit::records::Entity>,
    to: &unit::shelf::Version<unit::records::Entity>,
) -> Result<Result<record::path::Move, record::refusal::Refusal>, engine::kind_rules::refusal::Rule> {
    let declared = engine::kind_rules::judge::Declared::between(loop {}, loop {}, from, loop {}, to)?;
    Ok(declared.moving(loop {}))
}
