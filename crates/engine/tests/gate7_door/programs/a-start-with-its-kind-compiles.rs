// expect: compiles
// The good case beside the refused programs: a start made from the kind version it is of, which gives its kind, its version and its sides.
pub fn started(version: &unit::shelf::Version<unit::records::Entity>) -> Result<engine::command::Starting, record::refusal::Refusal> {
    engine::command::Starting::of_version(version)
}
