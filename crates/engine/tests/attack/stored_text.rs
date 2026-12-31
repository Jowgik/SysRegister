//! Adversarial (2026-11-14): outside text the record keeps, attacked where it is admitted. A reason no reader can see is no
//! reason (founder, 2026-11-14: "Invisible is blank"), and a declared text choice the store's text column cannot hold is
//! refused before the store.

use crate::common::World;
use support::failure::Failure;
use engine::command::Command;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::FactRefusal;
use engine::refusal::Refusal;
use transaction::refusal::Refusal as TransactionRefusal;

#[test]
fn audited_a_reason_no_reader_can_see_is_not_a_reason() -> Result<(), Failure> {
    let world = World::mounting().with_nodes();
    let _built = Command::new(world.received()?, String::from("paid\u{200D}in full"), Vec::new())?;
    for unseen in ["\u{200B}", "\u{200C}\u{200D}", "\u{2060}", "\u{FEFF}", "\u{180E}", "\u{00AD}", "\u{0001}", "\u{001B}", "\u{007F}", "\u{0008}\u{0008}"] {
        match Command::new(world.received()?, String::from(unseen), Vec::new()) {
            Err(Refusal::Transaction(TransactionRefusal::ReasonBlank)) => {}
            other => return Err(Failure::unrefused(&TransactionRefusal::ReasonBlank, &other).within(unseen)),
        }
    }
    Ok(())
}

#[test]
fn connected_a_declared_text_choice_holding_nul_is_refused_before_the_store() -> Result<(), Failure> {
    // A text of letters, 1 to 10 long.
    let letters = engine::declaration::format::of([engine::declaration::fact::Class::Letter])?;
    let stated = |choices: &[&str]| StatedLimits::text_of(1, 10, letters.clone(), choices);
    let _declared = FactDeclaration::parse(&base::id::issue().to_string(), &stated(&["open", "shut"]))?;
    match FactDeclaration::parse(&base::id::issue().to_string(), &stated(&["op\u{0}en"])) {
        Err(FactRefusal::ChoiceOutsideLimits) => Ok(()),
        other => Err(Failure::unrefused(&FactRefusal::ChoiceOutsideLimits, &other.map(|_declared| ()))),
    }
}
