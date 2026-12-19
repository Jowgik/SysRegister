// expect: compiles
// The good case beside the two refused programs: a mod made by its parser, given to a kind property by its constructor.
pub fn made() -> Result<record::start::Under, record::refusal::Refusal> {
    record::start::Under::modded("listing", 1, record::start::Modded::of(2, b"open")?)
}
