// expect: E0603 private
// founder, 2026-11-20: "FIX PROPERLY". The one function that reads the stated values as a version, before any declaration is asked, is private
// to the carried module: a `Carried` outside it is made by a door that asks the declarations (`declared`, `moved`, `read`), so the check
// of JG056 is not skipped.
pub fn wrong<'f>(
    facts: impl Iterator<Item = (base::id::Uuid, &'f base::fact::FactValue)>,
) -> Result<(engine::kind_rules::carried::Act, base::id::Uuid, engine::kind_rules::kinds::Held), engine::kind_rules::refusal::Rule> {
    let facts: std::collections::BTreeMap<_, _> = facts.collect();
    engine::kind_rules::carried::version_of(&facts)
}
