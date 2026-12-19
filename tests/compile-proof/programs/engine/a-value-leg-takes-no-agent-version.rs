// expect: E0308 arguments to this function are incorrect
// founder-rulings.md, 2026-11-13: "no runtime. all must be typed."; glossary, Entity: "with none declared, every value move on it is
// refused". `Declared::between` takes the version of an entity kind. The version of an agent kind, which holds no value, is another type,
// so a leg on a unit of an agent kind does not compile.
pub fn wrong(agent: &unit::shelf::Version<unit::agent::Agent>) -> Result<engine::kind_rules::judge::Declared, engine::kind_rules::refusal::Rule> {
    engine::kind_rules::judge::Declared::between(loop {}, loop {}, agent, loop {}, agent)
}
