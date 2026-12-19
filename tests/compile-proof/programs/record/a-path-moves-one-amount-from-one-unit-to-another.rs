// expect: E0061 takes 4 arguments but 5 arguments were supplied
// A path lowers the holding of the unit it leaves and raises the holding of the unit it reaches by one amount: it has no second
// amount, so no path changes the two holdings by amounts that do not sum to zero, and no transaction made of paths can fail to
// balance in a measure (rule 5).
pub fn wrong() -> Result<record::path::Move, record::refusal::Refusal> {
    record::path::Move::new(loop {}, loop {}, loop {}, loop {}, loop {})
}
