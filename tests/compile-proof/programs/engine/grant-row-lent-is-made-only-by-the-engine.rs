// expect: E0624 associated function `of` is private
// A lent grant row, the only kind the store writes, is made only inside the engine's grant path (crates/engine/src/grant.rs,
// `Row::of`): no caller outside the engine makes a grant node's row to write (design.md E2, E7).
pub fn wrong() -> engine::grant::Row {
    engine::grant::Row::of(loop {}, loop {}, loop {})
}
