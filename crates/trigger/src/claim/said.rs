//! What a trigger says.

use super::custom::Custom;
use super::named::Named;
use super::operation_key::OperationKey;
use crate::key::OriginKey;
use crate::refusal::Refusal;
use base::id::Uuid;

/// What a trigger says: its wall, id, origin, the agent and action it names, the hash of what it asks and its custom key. What
/// it asks is a whole command: the hash is the one formula of `base::leaf` over every field of the command the origin sends
/// (design.md E1; founder-rulings.md#trigger-and-action, "B is ok."), and the writer rebuilds it from the command it runs.
/// It holds no time: a trigger's time is the system's, set when the claim is proven, so no origin can state one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub(super) wall: Uuid,
    pub(super) id: Uuid,
    pub(super) origin: Uuid,
    pub(super) agent: Uuid,
    pub(super) action: Uuid,
    pub(super) payload: [u8; 32],
    pub(super) custom: Custom,
}

impl Claim {
    /// A claim of the origin that holds `key`, each id given by its name (`named`), with its custom key (`Custom`), held to
    /// its one check. The origin is the key's own, never a bare id of the caller's.
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or `TextHoldsNul`, as `Custom` checks the key.
    pub fn new(key: &OriginKey, named: impl Fn(Named) -> Uuid, payload: [u8; 32], custom: Custom) -> Result<Self, Refusal> {
        Self::made(key.origin(), named, payload, custom)
    }

    /// A claim of a kind's cause, which no key signs: the wall's own writer starts the act, so the claim's origin is the wall
    /// itself (`named(Named::Wall)`), each id given by its name as `new` does, with a custom key (`Custom::Key`) naming the one
    /// act this cause starts, so the same cause is the same ask.
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or `TextHoldsNul`, as `new`.
    pub fn started(named: impl Fn(Named) -> Uuid, payload: [u8; 32], custom: Custom) -> Result<Self, Refusal> {
        let origin = named(Named::Wall);
        Self::made(origin, named, payload, custom)
    }

    /// A claim of `origin`: the key's, the wall's for a cause, or a delivered or stored proof's (`Received::restored`), which
    /// stands only with that proof and is proven by `Received::verify`.
    pub(super) fn made(origin: Uuid, named: impl Fn(Named) -> Uuid, payload: [u8; 32], custom: Custom) -> Result<Self, Refusal> {
        let custom = custom.checked()?;
        Ok(Self {
            wall: named(Named::Wall),
            id: named(Named::Id),
            origin,
            agent: named(Named::Agent),
            action: named(Named::Action),
            payload,
            custom,
        })
    }

    /// The wall the claim names.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The trigger id the claim names.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The origin that makes the claim.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.origin
    }

    /// The agent the claim names.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The action the claim names.
    #[must_use]
    pub const fn action(&self) -> Uuid {
        self.action
    }

    /// The hash of what the claim asks.
    #[must_use]
    pub const fn payload(&self) -> [u8; 32] {
        self.payload
    }

    /// Its custom key, or that it has none.
    #[must_use]
    pub const fn custom(&self) -> &Custom {
        &self.custom
    }

    /// The typed engine operation identity the claim carries, or none when it names no key. The identity is the origin and the
    /// key text, independent of the trigger id `id` and of the caller's framework call id.
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or the abstract unit's text refusal for a key text outside its one check.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, Refusal> {
        OperationKey::of(self.origin, &self.custom)
    }
}
