// expect: E0624 associated function `of` is private
// A lent grant row is made only inside the engine's grant path.
pub fn made(wall: base::id::Uuid, node: base::id::Uuid, operation: action::operation::Operation) -> engine::grant::Row {
    engine::grant::Row::of(wall, node, operation, engine::grant::Clauses::open())
}
