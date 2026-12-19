//! A declaring act, sealed, as a wall's move carries it.

use action::Action;
use base::mark::Read;
use seal::block::Stored;
use seal::tree::Proof;

/// A declaring act, sealed, as a wall's move carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaring {
    pub(super) action: Action<Read>,
    pub(super) block: Stored,
    pub(super) proof: Proof,
    pub(super) signature: [u8; 64],
}

impl Declaring {
    /// The declaring act `action`, the block `block` of the project's wall that sealed it, the proof `proof` of its leaf in the block's
    /// actions table and the sealer's signature `signature` of the block's head. Nothing is checked here: `proves` checks all of it
    /// against the sealer's key, when a move is judged.
    #[must_use]
    pub fn of<M>(action: &Action<M>, block: Stored, proof: Proof, signature: [u8; 64]) -> Self {
        Self { action: action.kept(), block, proof, signature }
    }

    /// The action of the declaring act, as the wall stored it.
    #[must_use]
    pub const fn action(&self) -> &Action<Read> {
        &self.action
    }

    /// The block of the project's wall that sealed the act, as held: its head is checked by `proves`.
    #[must_use]
    pub const fn block(&self) -> &Stored {
        &self.block
    }

    /// The proof of the action's leaf among the leaves the block wrote in the actions table.
    #[must_use]
    pub const fn proof(&self) -> &Proof {
        &self.proof
    }

    /// The sealer's signature of the block's head.
    #[must_use]
    pub const fn signature(&self) -> &[u8; 64] {
        &self.signature
    }
}
