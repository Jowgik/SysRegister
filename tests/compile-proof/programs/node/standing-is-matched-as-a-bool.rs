// expect: E0308 mismatched types
// design.md section 3, "join or leave": a membership stands by the step of its last row, a closed case, never a flag.
pub fn wrong(standing: &node::roster::Standing) -> node::refusal::Refusal {
    match standing.step() {
        true => node::refusal::Refusal::AlreadyMember,
        false => node::refusal::Refusal::NotMember,
    }
}
