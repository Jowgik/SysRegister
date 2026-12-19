// Seeded defect: an enum that borrows, marked #[non_exhaustive]. The exhaustive match outside the crate must fail to
// compile, and the check refuse.
#[derive(Debug)]
#[non_exhaustive]
pub enum Field<'a> {
    Text(&'a str),
    Absent,
}
