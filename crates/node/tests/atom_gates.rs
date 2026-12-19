//! The checked membership constructor refuses a run that is not the next of its (node, member), with the node's own code
//! (JG1026): a new change never carries a run out of sequence, and only the stored/read-back door (`Numbered::of`) takes a
//! row's numbers as stored.

use base::id::Uuid;
use base::mark::Read;
use node::change::{Change, Numbered, Step};
use node::member::Member;
use node::refusal::Refusal;
use node::roster::{Roster, Stood};

fn stored(wall: Uuid, node: Uuid, member: Member, sequence: i64) -> Result<Change<Read>, Refusal> {
    Change::stored(wall, Uuid::from_u128(9), 1, Numbered::of(member, node, Step::Join, sequence, 1, 1), [0; 32])
}

fn out_of_step(what: &str, got: Result<Numbered, Refusal>) -> Result<(), String> {
    match got {
        Err(found) if found == Refusal::MembershipsOutOfStep && found.code() == "JG1026" => Ok(()),
        other => Err(format!("{what}: want MembershipsOutOfStep (JG1026), got {other:?}")),
    }
}

#[test]
fn correct_a_run_out_of_sequence_is_refused_at_the_checked_constructor_jg1026() -> Result<(), String> {
    let wall = Uuid::from_u128(1);
    let (node, member) = (Uuid::from_u128(2), Member::Node(Uuid::from_u128(3)));

    // The first run of a (node, member) is 1: 2 is out of sequence.
    out_of_step("a first run of 2", Numbered::checked(member.clone(), node, Step::Join, 2, 1, 1, Stood::Never))?;
    let first = Numbered::checked(member.clone(), node, Step::Join, 1, 1, 1, Stood::Never).map_err(|refusal| format!("a first run of 1 refused: {refusal:?}"))?;

    // After a stored run of 1, the next is 2: 3 is out of sequence.
    let row = stored(wall, node, member.clone(), first.sequence()).map_err(|refusal| format!("a stored row refused: {refusal:?}"))?;
    let roster = Roster::from_latest(wall, &[row]).map_err(|refusal| format!("the roster refused: {refusal:?}"))?;
    let stood = roster.standing(node, member.clone());
    out_of_step("a run of 3 after 1", Numbered::checked(member.clone(), node, Step::Leave, 3, 2, 0, stood.clone()))?;
    let next = Numbered::checked(member, node, Step::Leave, 2, 2, 0, stood).map_err(|refusal| format!("the next run of 2 refused: {refusal:?}"))?;
    if next.sequence() == 2 { Ok(()) } else { Err(format!("the next run is {}", next.sequence())) }
}
