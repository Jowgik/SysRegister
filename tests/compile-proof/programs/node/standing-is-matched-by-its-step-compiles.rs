// expect: compiles
// Beside the wrong program: a standing gives the step of its last row, matched on join and leave.
pub fn right(standing: &node::roster::Standing) -> node::refusal::Refusal {
    match standing.step() {
        node::change::Step::Join => node::refusal::Refusal::AlreadyMember,
        node::change::Step::Leave => node::refusal::Refusal::NotMember,
    }
}
