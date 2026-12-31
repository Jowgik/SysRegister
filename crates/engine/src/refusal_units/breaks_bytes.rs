//! What breaks a unit or a node, as the bytes its stored row holds.

use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::{Breaks, Limit, Said};
use crate::refusal::Refusal;
use base::Passed;
use base::codec::{Part, Put, Take};
use base::refusal::Refusal as UnitRefusal;
use operators::refusal::Refusal as OperatorRefusal;
use unit::membership::{Count, Top, TopCase};
use unit::refusal::Refusal as KindRefusal;

// The case number a stored suggestion writes for what breaks: one table, read back by `from_number`, each number given once and never
// moved.
base::numbered!(
    data Breaks, number, BreaksCase, UnitRefusal::BodyMalformed,
    Breaks::StateNotNamed { .. } = 1 as StateNotNamed,
    Breaks::NodeStateNotNamed { .. } = 2 as NodeStateNotNamed,
    Breaks::MemberStateNotNamed { .. } = 3 as MemberStateNotNamed,
    Breaks::NodeHoldsOutsideLimit { .. } = 4 as NodeHoldsOutsideLimit,
    Breaks::MemberInOutsideLimit { .. } = 5 as MemberInOutsideLimit,
    Breaks::PairRepeated = 6 as PairRepeated,
    Breaks::NodesAlike = 7 as NodesAlike,
    Breaks::RuleNotHeld(_) = 8 as RuleNotHeld,
    Breaks::FactValueRepeated { .. } = 9 as FactValueRepeated,
    Breaks::Refused(_) = 10 as Refused,
    // 11 names no case: crates/engine/tests/refusal_units/bytes.rs holds it as the number of no case.
    Breaks::KindRetired { .. } = 12 as KindRetired,
);

/// The states a version names: their count, then each name.
fn put_names(names: &[String], put: &mut Vec<u8>) {
    put.count(names.len());
    for name in names {
        put.text(name);
    }
}

/// The states `put_names` wrote.
fn take_names<'a, T: Take<'a>>(take: &mut T) -> Result<Vec<String>, UnitRefusal> {
    let mut names = Vec::new();
    for _each in 0..take.count()? {
        names.push(take.text()?.to_owned());
    }
    Ok(names)
}

/// A refusal: its pass path (`Passed::passage_bytes`), then its number.
fn put_refusal(refusal: &impl Passed, number: i64, put: &mut Vec<u8>) {
    put.bytes(&refusal.passage_bytes());
    put.number(number);
}

/// The refusal `put_refusal` wrote, read by its own tables.
fn take_refusal<'a, R: Passed, T: Take<'a>>(take: &mut T) -> Result<R, UnitRefusal> {
    let passage = take.bytes()?;
    R::from_stored(passage, take.number()?)
}

/// A state as it is said: yes and its text, or no when it is withheld.
impl Part for Said {
    type Refusal = UnitRefusal;

    fn put(&self, put: &mut Vec<u8>) {
        match self {
            Self::Value(state) => {
                put.yes_no(true);
                put.text(state);
            }
            Self::Withheld => put.yes_no(false),
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, UnitRefusal> {
        if take.yes_no()? { Ok(Self::Value(take.text()?.to_owned())) } else { Ok(Self::Withheld) }
    }
}

/// A limit: its fewest, then the number of its most's case and the most when it has one.
impl Part for Limit {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        let most = self.highest();
        put.count(self.lowest());
        put.number(most.number());
        match most {
            Top::Unbounded => {}
            Top::AtMost(most) => put.count(most),
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let lowest = take.count()?;
        let count = match TopCase::from_number(take.number()?).map_err(Rule::Unit)? {
            TopCase::Unbounded => Count::at_least(lowest),
            TopCase::AtMost => Count::between(lowest, take.count()?).map_err(Rule::Unit)?,
        };
        Ok(Self::of(&count))
    }
}

/// What breaks, one case each: the number of the case, then its parts in the order the case states them.
impl Part for Breaks {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::StateNotNamed { attribute, state, named, reachable } => {
                put.id(*attribute);
                state.put(put);
                put_names(named, put);
                put_names(reachable, put);
            }
            Self::NodeStateNotNamed { attribute, state, named } => {
                put.id(*attribute);
                state.put(put);
                put_names(named, put);
            }
            Self::MemberStateNotNamed { member, state, named } => {
                put.id(*member);
                state.put(put);
                put_names(named, put);
            }
            Self::NodeHoldsOutsideLimit { node_state, member_state, held, limit } => {
                put.text(node_state);
                put.text(member_state);
                put.count(*held);
                limit.put(put);
            }
            Self::MemberInOutsideLimit { member, node_state, member_state, held, limit } => {
                put.id(*member);
                put.text(node_state);
                put.text(member_state);
                put.count(*held);
                limit.put(put);
            }
            Self::PairRepeated | Self::NodesAlike => {}
            Self::RuleNotHeld(refusal) => put_refusal(refusal, refusal.number(), put),
            Self::FactValueRepeated { attribute } => put.id(*attribute),
            Self::Refused(refusal) => put_refusal(refusal, refusal.number(), put),
            Self::KindRetired { kind, at } => {
                put.text(kind);
                put.number(*at);
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        Ok(match BreaksCase::from_number(take.number()?)? {
            BreaksCase::StateNotNamed => Self::StateNotNamed { attribute: take.id()?, state: Said::take(take)?, named: take_names(take)?, reachable: take_names(take)? },
            BreaksCase::NodeStateNotNamed => Self::NodeStateNotNamed { attribute: take.id()?, state: Said::take(take)?, named: take_names(take)? },
            BreaksCase::MemberStateNotNamed => Self::MemberStateNotNamed { member: take.id()?, state: Said::take(take)?, named: take_names(take)? },
            BreaksCase::NodeHoldsOutsideLimit => {
                Self::NodeHoldsOutsideLimit { node_state: take.text()?.to_owned(), member_state: take.text()?.to_owned(), held: take.count()?, limit: Limit::take(take)? }
            }
            BreaksCase::MemberInOutsideLimit => Self::MemberInOutsideLimit {
                member: take.id()?,
                node_state: take.text()?.to_owned(),
                member_state: take.text()?.to_owned(),
                held: take.count()?,
                limit: Limit::take(take)?,
            },
            BreaksCase::PairRepeated => Self::PairRepeated,
            BreaksCase::NodesAlike => Self::NodesAlike,
            BreaksCase::RuleNotHeld => Self::RuleNotHeld(take_refusal::<OperatorRefusal, T>(take)?),
            BreaksCase::FactValueRepeated => Self::FactValueRepeated { attribute: take.id()? },
            BreaksCase::Refused => Self::Refused(take_refusal::<KindRefusal, T>(take)?),
            BreaksCase::KindRetired => Self::KindRetired { kind: take.text()?.to_owned(), at: take.number()? },
        })
    }
}
