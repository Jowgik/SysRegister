//! A list's count is a number whoever wrote the bytes chose, so it never sizes memory (`base::codec::Take::each`): a list that says it
//! holds more parts than any memory could is refused at the first part it lacks, under the refusal of its source, and never stops the
//! process. Each list a kind's body, a step and a text's stated values hold is read with the greatest count a count can be. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation as Primitive;
use base::codec::{Caller, Part as _, Put as _, Take as _};
use base::fact::FactValue;
use engine::declaration::fact::Choices;
use support::failure::{Failure, same};
use unit::operations::{Operation, StepCase};
use unit::shelf::Body;
use unit::transactions::{Atomicity, Transaction};

/// What a list cut short is refused with, read as the store's bytes and as a caller's.
const CUT_SHORT: (Option<&str>, Option<&str>) = (Some("JG219"), Some("JG1907"));

/// The bytes `before` writes, then the greatest count and no part.
fn endless(before: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut put = Vec::new();
    before(&mut put);
    put.count(usize::MAX);
    put
}

/// The codes the body `bytes` are of is refused with, read as the store's bytes and as a caller's.
fn body<B: Body>(bytes: &[u8]) -> (Option<&'static str>, Option<&'static str>) {
    let mut stored = bytes;
    let mut sent = Caller::over(bytes);
    (B::get(&mut stored).err().map(|refusal| refusal.code()), B::get(&mut sent).err().map(|refusal| refusal.code()))
}

/// An operation kind's bytes up to its steps: no parameter, no unit parameter and the grant it needs.
fn up_to_steps(put: &mut Vec<u8>) {
    put.count(0);
    put.count(0);
    put.number(Primitive::Start.number());
}

/// An operation kind's bytes up to the parts of its one step, of `case`.
fn one_step(put: &mut Vec<u8>, case: &StepCase) {
    up_to_steps(put);
    put.count(1);
    put.number(case.number());
}

#[test]
fn enforced_a_list_of_parts_whose_count_no_memory_holds_is_refused_at_its_first_missing_part() -> Result<(), Failure> {
    let bytes = endless(|_nothing_before| {});
    let mut stored = bytes.as_slice();
    let mut sent = Caller::over(&bytes);
    let refused = (Vec::<FactValue>::take(&mut stored).err().map(|refusal| refusal.code()), Vec::<FactValue>::take(&mut sent).err().map(|refusal| refusal.code()));
    same("a list of facts", &refused, &CUT_SHORT)
}

#[test]
fn enforced_a_transaction_kind_whose_count_no_memory_holds_is_refused_at_its_first_missing_part() -> Result<(), Failure> {
    let effects = endless(|put| put.number(Atomicity::Whole.number()));
    same("its effects", &body::<Transaction>(&effects), &CUT_SHORT)?;
    let marks = endless(|put| {
        put.number(Atomicity::Whole.number());
        put.count(0);
    });
    same("its marked attributes", &body::<Transaction>(&marks), &CUT_SHORT)
}

#[test]
fn enforced_an_operation_kind_whose_count_no_memory_holds_is_refused_at_its_first_missing_part() -> Result<(), Failure> {
    same("its parameters", &body::<Operation>(&endless(|_nothing_before| {})), &CUT_SHORT)?;
    same("its steps", &body::<Operation>(&endless(up_to_steps)), &CUT_SHORT)?;
    let marks = endless(|put| {
        up_to_steps(put);
        put.count(0);
    });
    same("its marked attributes", &body::<Operation>(&marks), &CUT_SHORT)?;
    let facts = endless(|put| {
        one_step(put, &StepCase::Start);
        put.text("made");
        put.text("account");
    });
    same("the facts of a step", &body::<Operation>(&facts), &CUT_SHORT)?;
    let members = endless(|put| {
        one_step(put, &StepCase::JoinInto);
        put.text("node");
    });
    same("the members of a step", &body::<Operation>(&members), &CUT_SHORT)?;
    let arguments = endless(|put| {
        one_step(put, &StepCase::Call);
        put.text("called");
    });
    same("the arguments of a call", &body::<Operation>(&arguments), &CUT_SHORT)
}

#[test]
fn enforced_a_texts_stated_values_whose_count_no_memory_holds_are_refused_at_the_first_missing_one() -> Result<(), Failure> {
    let refused = Choices::decoded(&endless(|_nothing_before| {})).err().map(|refusal| refusal.code());
    same("the stated values", &refused, &Some("JG219"))
}
