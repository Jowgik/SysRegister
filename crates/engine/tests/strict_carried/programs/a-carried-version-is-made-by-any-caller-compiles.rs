// expect: compiles
// `Carried` is a plain value any caller builds from a version (`Carried::declared`, `Carried::moved`): no type holds "a version checked
// against the wall", so its check is the writer's, at the one door that puts a version in force.
pub fn right(project: base::id::Uuid, version: &unit::shelf::Version<unit::records::Entity>) -> Result<engine::kind_rules::carried::Carried, engine::cause::Cause> {
    engine::kind_rules::carried::Carried::declared(project, version, std::iter::empty::<&engine::declaration::fact::FactDeclaration>())
}
