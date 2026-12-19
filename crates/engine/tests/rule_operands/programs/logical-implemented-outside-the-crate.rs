// expect: E0277 the trait bound `Flag: Equatable` is not satisfied
#[derive(Clone, PartialEq, Eq)]
pub struct Flag(pub u8);
impl operators::compare::Logical for Flag {
    fn holds(self) -> bool {
        self.0 != 0
    }
}
