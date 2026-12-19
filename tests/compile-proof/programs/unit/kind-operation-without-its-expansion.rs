// expect: E0451 are private
// An operation kind is parameters, the one grant it needs and an expansion that calls it (design.md 4.5): `Operation` has no public field, so no kind stands with a grant none of its steps uses or a step that names no parameter.
pub fn wrong(grant: action::operation::Operation) -> unit::operations::Operation {
    unit::operations::Operation { parameters: loop {}, grant, expansion: Vec::new(), guards: loop {}, attributes: loop {} }
}
