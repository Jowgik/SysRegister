// expect: compiles
// Beside carried-is-made-by-its-fields.rs: a version carried by an act is made from the kind version it carries, the project that declared it and the project's sealed act that declared it and the proof that its attributes are declared (`Carried::moved`).
pub fn right(project: base::id::Uuid, version: &unit::shelf::Version<unit::transactions::Transaction>, declaring: engine::kind_rules::declaring::Declaring, covers: &[engine::declaration::fact::FactDeclaration]) -> Result<engine::kind_rules::carried::Carried, engine::cause::Cause> {
    engine::kind_rules::carried::Carried::moved(project, version, declaring, covers)
}
