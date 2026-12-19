// expect: E0599 no method named `describes` found for struct `Stating`
// Item 1: the judge of a node's facts, `describes`, is a method of the declared kind, not of the kind as it is stated: a stating judges nothing.
pub fn wrong(stating: unit::membership::Stating) -> Result<(), unit::refusal::Refusal> {
    stating.describes(&[])
}
