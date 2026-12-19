//! The count of the acts of a window, by outcome, code and agent.

use super::answers::AgentOperationsAnswer;
use base::id::Uuid;
use contract::acts::CodeCountAnswer;
use contract::refusal::Refusal;
use contract::wire::counted;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// The agents an environment lists, those with the most acts.
const AGENTS: usize = 100;

/// How many acts were accepted and refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Came {
    pub(super) accepted: usize,
    pub(super) refused: usize,
}

impl Came {
    /// A count of no act.
    pub(super) const fn none() -> Self {
        Self { accepted: 0, refused: 0 }
    }

    /// These and `other` together.
    pub(super) fn with(self, other: Self) -> Result<Self, Refusal> {
        Ok(Self { accepted: sum(self.accepted, other.accepted)?, refused: sum(self.refused, other.refused)? })
    }

    /// How many acts in all.
    pub(super) fn total(self) -> Result<usize, Refusal> {
        sum(self.accepted, self.refused)
    }
}

/// `one` and `other` together, refused as the seal's `CountBeyondRange` when they do not fit.
fn sum(one: usize, other: usize) -> Result<usize, Refusal> {
    one.checked_add(other).ok_or_else(|| Refusal::from(engine::refusal::Refusal::from(seal::refusal::Refusal::CountBeyondRange)))
}

/// The count of a window's acts: all of them, the refused by code, and each agent's.
#[derive(Debug)]
pub struct Tally {
    pub(super) all: Came,
    pub(super) codes: BTreeMap<String, usize>,
    agents: BTreeMap<Uuid, Came>,
}

impl Tally {
    /// A count of no act.
    pub(super) const fn none() -> Self {
        Self { all: Came::none(), codes: BTreeMap::new(), agents: BTreeMap::new() }
    }

    /// One more act of `agent`, refused with `code` when it names one.
    pub(super) fn act(&mut self, agent: Uuid, code: Option<&str>) -> Result<(), Refusal> {
        let one = match code {
            Some(_code) => Came { accepted: 0, refused: 1 },
            None => Came { accepted: 1, refused: 0 },
        };
        self.all = self.all.with(one)?;
        if let Some(code) = code {
            add_code(&mut self.codes, code, 1)?;
        }
        let held = self.agents.entry(agent).or_insert(Came::none());
        *held = held.with(one)?;
        Ok(())
    }

    /// The agents with the most acts, at most `AGENTS`, those of as many in the order of their ids, and how many more acted.
    pub(super) fn agents(&self) -> Result<(Vec<AgentOperationsAnswer>, usize), Refusal> {
        let mut ranked = Vec::with_capacity(self.agents.len());
        for (agent, came) in &self.agents {
            ranked.push((Reverse(came.total()?), *agent, *came));
        }
        ranked.sort_unstable_by_key(|(total, agent, _came)| (*total, *agent));
        let beyond = ranked.len().saturating_sub(AGENTS);
        let mut shown = Vec::new();
        for (_total, agent, came) in ranked.into_iter().take(AGENTS) {
            shown.push(AgentOperationsAnswer { agent: agent.to_string(), accepted: counted(came.accepted)?, refused: counted(came.refused)? });
        }
        Ok((shown, beyond))
    }
}

/// `acts` more acts refused with `code`.
pub(super) fn add_code(codes: &mut BTreeMap<String, usize>, code: &str, acts: usize) -> Result<(), Refusal> {
    let held = codes.entry(String::from(code)).or_insert(0);
    *held = sum(*held, acts)?;
    Ok(())
}

/// The refused by code as the wire shows them, in the order of the codes.
pub(super) fn codes_shown(codes: &BTreeMap<String, usize>) -> Result<Vec<CodeCountAnswer>, Refusal> {
    codes.iter().map(|(code, acts)| Ok(CodeCountAnswer { code: code.clone(), acts: counted(*acts)? })).collect()
}
