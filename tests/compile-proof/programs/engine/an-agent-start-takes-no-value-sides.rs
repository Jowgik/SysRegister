// expect: E0061 this function takes 1 argument but 2 arguments were supplied
// founder, 2026-11-20: "no runtime. all must be typed.": the sides of a start under an agent kind are the agent kind's (it declares
// no value), so a start of an agent that owes or holds value has no maker: `Starting::of_version` takes no sides, whatever kind it is given.
pub fn wrong(agent: &unit::shelf::Version<unit::agent::Agent>) -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version(agent, record::value::Sides::declare(record::value::Permit::Allowed, record::value::Permit::Allowed))
}
