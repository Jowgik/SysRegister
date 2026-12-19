// expect: compiles
// Beside the wrong programs: a claim of the origin's key, every id given by its name, in any order.
pub fn right(
    key: &trigger::key::OriginKey,
    wall: base::id::Uuid,
    id: base::id::Uuid,
    agent: base::id::Uuid,
    action: base::id::Uuid,
) -> Result<trigger::claim::Claim, trigger::refusal::Refusal> {
    use trigger::claim::Named;
    let named = |name| match name { Named::Action => action, Named::Agent => agent, Named::Id => id, Named::Wall => wall };
    trigger::claim::Claim::new(key, named, loop {}, trigger::claim::Custom::Absent)
}
