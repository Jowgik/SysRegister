//! The ceiling of one act (founder-rulings.md#identity-agent-permission, Decided 2026-11-15d, 1): "an act has a ceiling of
//! paths, facts and memberships, set below the size at which one act alone reaches R15's p99 50 ms on an idle box
//! (reliability), an act over it refused with its own code". A wall has one writer (founder-rulings.md#transaction, "2. W1")
//! and an act holds the writer's turn whole (design.md section 6, step 3), so one act's size bounds how long every other act
//! of its wall waits. Each ceiling's number is `base::limits`'s, named here as the act's own; the writer counts an act and holds the counts to them before its plan
//! is made (`Within::of`). The values are read from the release run of `crates/engine/tests/bars/act_size.rs` (run ceil-m,
//! 2026-11-15, box c6i.8xlarge, its own containers only), the slowest of five acts at each size: paths 39.5 ms at 200 and
//! 81.2 ms at 500, facts 18.1 ms at 200 and 54.3 ms at 500, memberships 38.9 ms at 200 and 90.5 ms at 500. Each ceiling is the
//! largest measured size whose slowest act stayed under 50 ms. A start states its state (design.md 4.8) and asks no
//! membership; its state belongs to the start and counts with it, not with the facts (design.md section 6), so the units an act
//! begins have a ceiling of their own (Decided 2026-11-15e, 2), read from run ceil-s (the same test, 2026-11-15, the same box
//! type, its own containers only, when a start stated no fact): starts 19.2 ms at 200, 37.5 ms at 500 and 84.9 ms at 1,000. Facts were raised from 200 to 500 on the founder's
//! "ok. raise it" (2026-11-18, founder-rulings.md#cell-and-scale), read from run ceiling-probe (2026-11-17, the multi-writer
//! lane with the ceilings lifted, box c6i.8xlarge): facts 18.8 ms at 200, 40.1 ms at 500 and 75.7 ms at 1,000.

use crate::refusal::Refusal;
use base::limits;

/// The most paths one act moves value by.
pub const PATHS: usize = limits::ACT_PATHS;
/// The most facts one act states: those of its starts but the state of each, which counts with its start, of its changes of units and nodes, of the nodes it begins, of its
/// action and of its transaction.
pub const FACTS: usize = limits::ACT_FACTS;
/// The most memberships one act asks: its joins, its leaves, and the members of the nodes it begins.
pub const MEMBERSHIPS: usize = limits::ACT_MEMBERSHIPS;
/// The most units one act begins, with or without facts.
pub const STARTS: usize = limits::ACT_STARTS;

/// What one act asks, counted and held under every ceiling: made only by `Within::of`, so a value of it is an act's counts
/// that no ceiling refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Within {
    paths: usize,
    facts: usize,
    memberships: usize,
    starts: usize,
}

impl Within {
    /// An act's counts of paths, facts, memberships and starts, each held to its ceiling.
    ///
    /// # Errors
    /// `PathsOverCeiling`, `FactsOverCeiling`, `MembershipsOverCeiling` or `StartsOverCeiling`, the first of the four, in that
    /// order, whose count is over its ceiling.
    pub const fn of(paths: usize, facts: usize, memberships: usize, starts: usize) -> Result<Self, Refusal> {
        if paths > PATHS {
            return Err(Refusal::PathsOverCeiling);
        }
        if facts > FACTS {
            return Err(Refusal::FactsOverCeiling);
        }
        if memberships > MEMBERSHIPS {
            return Err(Refusal::MembershipsOverCeiling);
        }
        if starts > STARTS {
            return Err(Refusal::StartsOverCeiling);
        }
        Ok(Self { paths, facts, memberships, starts })
    }

    /// The act's paths.
    #[must_use]
    pub const fn paths(&self) -> usize {
        self.paths
    }

    /// The act's facts.
    #[must_use]
    pub const fn facts(&self) -> usize {
        self.facts
    }

    /// The act's memberships.
    #[must_use]
    pub const fn memberships(&self) -> usize {
        self.memberships
    }

    /// The units the act begins.
    #[must_use]
    pub const fn starts(&self) -> usize {
        self.starts
    }
}
