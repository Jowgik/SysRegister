// expect: E0599 no method named `found`
// The starts the engine read are `Starts`, held by wall and unit and made only by `Start::held` (audit P13): a plain slice of
// starts, scanned for a unit, has no such method.
pub fn wrong(starts: &[record::start::Start], wall: base::id::Uuid, unit: base::id::Uuid) -> bool {
    starts.found(wall, unit).is_ok()
}
