//! What breaks a unit, as the bytes its stored row holds: every case reads back as it was written, and bytes that are no case are refused.

use base::codec::{Part, Take as _};
use engine::kind_rules::suggest::{Breaks, Limit, Said};
use support::failure::{Failure, same};
use unit::membership::Count;

/// One of each case, each part of it stated.
fn cases() -> Result<Vec<Breaks>, Failure> {
    let (id, named) = (base::id::issue(), vec![String::from("held"), String::from("open")]);
    Ok(vec![
        Breaks::StateNotNamed { attribute: id, state: Said::Value(String::from("sold")), named: named.clone(), reachable: vec![String::from("open")] },
        Breaks::StateNotNamed { attribute: id, state: Said::Withheld, named: named.clone(), reachable: Vec::new() },
        Breaks::NodeStateNotNamed { attribute: id, state: Said::Value(String::from("shut")), named: named.clone() },
        Breaks::MemberStateNotNamed { member: id, state: Said::Withheld, named },
        Breaks::NodeHoldsOutsideLimit { node_state: String::from("open"), member_state: String::from("held"), held: 3, limit: Limit::of(&Count::between(1, 2)?) },
        Breaks::MemberInOutsideLimit { member: id, node_state: String::from("open"), member_state: String::from("held"), held: 0, limit: Limit::of(&Count::at_least(1)) },
        Breaks::PairRepeated,
        Breaks::NodesAlike,
        Breaks::RuleNotHeld(operators::refusal::Refusal::MustBeLess),
        Breaks::RuleNotHeld(operators::refusal::Refusal::Unit(base::refusal::Refusal::TextTooLong)),
        Breaks::FactValueRepeated { attribute: id },
        Breaks::Refused(unit::refusal::Refusal::NodeSizeWrong),
    ])
}

#[test]
fn correct_every_case_reads_back_as_it_was_written_and_bytes_cut_short_are_refused() -> Result<(), Failure> {
    for breaks in cases()? {
        let mut written = Vec::new();
        breaks.put(&mut written);
        let mut rest = written.as_slice();
        same("the case read back", &Breaks::take(&mut rest)?, &breaks)?;
        rest.end()?;
        let mut short = written.split_last().map(|(_last, before)| before).ok_or_else(|| Failure::missing("byte written", &breaks))?;
        match Breaks::take(&mut short) {
            Err(engine::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed)) => {}
            other => return Err(Failure::unrefused(&base::refusal::Refusal::BodyMalformed, &other).within(&breaks)),
        }
    }
    let mut unknown = 11_i64.to_be_bytes().to_vec();
    unknown.extend([0_u8; 16]);
    match Breaks::take(&mut unknown.as_slice()) {
        Err(engine::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed)) => Ok(()),
        other => Err(Failure::unrefused(&base::refusal::Refusal::BodyMalformed, &other)),
    }
}
