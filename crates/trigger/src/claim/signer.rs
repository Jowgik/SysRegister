//! What an origin holds to sign its commands' triggers.

use super::custom::Custom;
use super::named::Named;
use super::operation_key::OperationKey;
use super::received::Received;
use super::said::Claim;
use crate::key::OriginKey;
use crate::refusal::Refusal;
use base::id::Uuid;

/// What an origin holds to sign the triggers of its commands: its private key, taken by move, the ids its claims name but the action,
/// which each command's call names (`sign`), and the custom key of its act. It makes the trigger of a command only from that command's hash (`sign`), so what it signs is what it
/// was shown. The secret stays inside the key, which has no getter and is never cloned; it is wiped when the signer leaves
/// scope; the engine is given the public key only (design.md E1).
#[derive(Debug)]
pub struct Signer {
    key: OriginKey,
    wall: Uuid,
    id: Uuid,
    agent: Uuid,
    custom: Custom,
}

impl Signer {
    /// A signer of the origin that takes `key`, its one owner from here, each id given by its name (`named`) but the action, which
    /// `named` is not asked for, with the custom key of the act (`Custom`), held to its one check.
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or `TextHoldsNul`, as `Custom` checks the key.
    pub fn new(key: OriginKey, named: impl Fn(Named) -> Uuid, custom: Custom) -> Result<Self, Refusal> {
        let custom = custom.checked()?;
        Ok(Self { key, wall: named(Named::Wall), id: named(Named::Id), agent: named(Named::Agent), custom })
    }

    /// The wall the signer's claims name.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The typed engine operation identity this signer puts on each claim it signs, or none when it names no key.
    ///
    /// # Errors
    /// As `OperationKey::of`.
    pub fn operation_key(&self) -> Result<Option<OperationKey>, Refusal> {
        OperationKey::of(self.key.origin(), &self.custom)
    }

    /// The trigger of the command whose hash is `command`, naming `action`: the action of what the command calls
    /// (`action::operation::Operation::action`). A claim of that hash, signed.
    ///
    /// # Errors
    /// A refusal of the abstract unit when the message cannot be made.
    pub fn sign(&self, command: [u8; 32], action: Uuid) -> Result<Received, Refusal> {
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => self.id,
            Named::Agent => self.agent,
            Named::Action => action,
        };
        Claim::made(self.key.origin(), named, command, self.custom.clone())?.sign(&self.key)
    }
}
