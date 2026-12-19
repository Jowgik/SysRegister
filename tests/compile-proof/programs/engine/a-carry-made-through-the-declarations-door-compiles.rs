// expect: compiles
// The control of the carried programs: the door takes the project's sealed declaring act and the fact declarations that stand for the
// version's attributes, and `carry` puts the kind in force from the `Carried` it made, the act proved against the sealer's key.
pub fn right<B: unit::shelf::Body>(
    kinds: &engine::kind_rules::kinds::WallKinds,
    project: base::id::Uuid,
    version: &unit::shelf::Version<B>,
    declaring: engine::kind_rules::declaring::Declaring,
    declaration: &engine::declaration::fact::FactDeclaration,
    time: i64,
    standing: &impl engine::kind_rules::act_plan::Standing,
    sealer: &engine::kind_rules::declaring::VerifyingKey,
) -> Result<Result<engine::kind_rules::kinds::WallKinds, engine::kind_rules::refusal::Rule>, engine::cause::Cause> {
    let carried = engine::kind_rules::carried::Carried::moved(project, version, declaring, [declaration])?;
    Ok(kinds.carry(&carried, base::id::issue(), time, standing, sealer))
}
