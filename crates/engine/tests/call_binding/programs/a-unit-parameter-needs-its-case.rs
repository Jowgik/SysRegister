// expect: E0004 non-exhaustive patterns
// A parameter type is a sealed pair of cases, matched without a wildcard: a match that leaves the unit case out is no program.
pub fn wrong(parameter: &unit::operations::ParameterType) -> bool {
    match parameter {
        unit::operations::ParameterType::Fact(_fact_type) => true,
    }
}
