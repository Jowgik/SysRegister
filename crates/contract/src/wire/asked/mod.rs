//! Is what a signed read asks, each by its number.

mod hashing;

/// What a signed read asks, each by its own number in the read's hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// The facts a unit holds now.
    Facts,
    /// The outcome of a transaction.
    Outcome,
    /// A replay of the wall's stored acts.
    Replay,
    /// The members of a node, with their join and leave rows.
    Members,
    /// Every version of a unit.
    Versions,
    /// The units of a kind, the kind named in the hash beside the wall.
    Units,
    /// The kinds the wall holds.
    Kinds,
    /// The sealer's signed head of the wall at a number.
    Heads,
    /// The sealed declaring act of a kind, the kind named in the hash beside the wall.
    Declaring,
    /// A deploy of a project's definitions to an environment, the environment named in the hash beside the wall.
    Deploy,
    /// The translation of an act body written with names, the body's exact text named in the hash beside the wall.
    Written,
    /// A unit read by fact names, the names listed in the hash beside the unit.
    Looked,
    /// Where a developer's key signs, the key's id in the hash.
    Place,
    /// The units of a kind held to a query (filter, order, page): the kind and the query's exact text listed in the hash beside the wall,
    /// its own domain, so it is no read of the kind's units by name.
    Query,
    /// The wall's usage meters (ADR 0008).
    Usage,
    /// The wall's acts list.
    Acts,
    /// The wall's webhook endpoints.
    Webhooks,
    /// The wall's readiness runs.
    ReadinessRuns,
    /// The wall's exports.
    Exports,
    /// A verification of the wall.
    Verify,
    /// The wall's request telemetry.
    Telemetry,
    /// How many units of each kind the reader reaches (contract 20).
    UnitCounts,
    /// One page of the units of a kind, its limit and cursor in the request's target (contract 20).
    UnitsPage,
    /// The keys of an agent and the grants it was given, the agent named in the request's target (contract 21).
    AgentKeys,
    /// One page of the nodes a unit has joined or left, the unit in the request's target (contract 21).
    UnitNodes,
    /// One page of the wall's grants (contract 21).
    Grants,
    /// One page of the versions of a kind, the kind in the request's target (contract 21).
    KindVersions,
    /// The wall's token keys, made or read (contract 22).
    TokenKeys,
    /// A unit's statement in a measure over a period.
    Statement,
    /// A unit as it stood at a system time.
    AsOf,
    /// A unit as it stood at a business date.
    Dated,
    /// A graph read: a query tree over the wall, its exact body in the request's hash (ADR 0019).
    Graph,
    /// A reserve act on one stable effect key.
    EffectReserve,
    /// A confirm act on one stable effect key.
    EffectConfirm,
    /// A release act on one stable effect key.
    EffectRelease,
    /// A reconcile act on one stable effect key.
    EffectReconcile,
}

impl Asked {
    const fn number(self) -> i64 {
        match self {
            Self::Facts => 1,
            Self::Outcome => 2,
            Self::Replay => 3,
            Self::Members => 4,
            Self::Versions => 5,
            Self::Units => 6,
            Self::Kinds => 7,
            Self::Heads => 8,
            Self::Declaring => 9,
            Self::Deploy => 10,
            Self::Written => 11,
            Self::Looked => 12,
            Self::Place => 13,
            Self::Query => 14,
            Self::Usage => 15,
            Self::Acts => 16,
            Self::Webhooks => 17,
            Self::ReadinessRuns => 18,
            Self::Exports => 19,
            Self::Verify => 20,
            Self::Telemetry => 21,
            Self::UnitCounts => 22,
            Self::UnitsPage => 23,
            Self::AgentKeys => 34,
            Self::UnitNodes => 24,
            Self::Grants => 25,
            Self::KindVersions => 26,
            Self::TokenKeys => 35,
            Self::Statement => 27,
            Self::AsOf => 28,
            Self::Dated => 29,
            Self::Graph => 36,
            Self::EffectReserve => 37,
            Self::EffectConfirm => 38,
            Self::EffectRelease => 39,
            Self::EffectReconcile => 40,
        }
    }
}
