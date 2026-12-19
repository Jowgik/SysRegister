// expect: E0308 mismatched types
// A wall's move holds the whole version: it is made from a `Version`, never from a name and a number, so no move names a version that was not declared whole.
pub fn wrong(project: base::id::Uuid, declaring: engine::kind_rules::declaring::Declaring, covers: &[engine::declaration::fact::FactDeclaration]) -> Result<engine::kind_rules::carried::Carried, engine::cause::Cause> {
    engine::kind_rules::carried::Carried::moved(project, &String::from("stage 3"), declaring, covers)
}
