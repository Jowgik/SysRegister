// expect: E0271 type mismatch
// founder, 2026-11-20: "FIX PROPERLY". The door of a carry takes the fact declarations that stand for the attributes the version names
// (`FactDeclaration`, made only by its parser). A bare list of attribute ids is no declaration, so a carry made from one is no program.
pub fn wrong<B: unit::shelf::Body>(
    project: base::id::Uuid,
    version: &unit::shelf::Version<B>,
    attributes: &Vec<base::id::Uuid>,
) -> Result<engine::kind_rules::carried::Carried, engine::cause::Cause> {
    engine::kind_rules::carried::Carried::declared(project, version, attributes)
}
