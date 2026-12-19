// expect: E0624 associated function `parse` is private
// design.md section 3: a transaction's membership changes are the ones its one request's roster numbered. Numbered changes are
// made into changes only inside the node crate, by `Linked::into_parts` from the one request it holds, so the numbered changes
// of two requests are never made one.
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, one: Vec<node::change::Numbered>, two: Vec<node::change::Numbered>) -> Result<node::change::Changes, node::refusal::Refusal> {
    node::change::Changes::parse(wall, tx, [one, two].concat())
}
