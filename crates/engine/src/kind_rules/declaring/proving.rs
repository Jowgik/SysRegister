//! Proves that the project's wall sealed a declaring act.

use crate::kind_rules::declaring::whole::Declaring;
use crate::kind_rules::refusal::Rule;
use action::Action;
use base::mark::Read;
use ed25519_dalek::VerifyingKey;
use seal::head::SignedHead;
use seal::table::Table;

impl Declaring {
    /// The act the project's wall sealed, once the seal is held: the head is the head of the block's fields (JG1295), the sealer signed
    /// it (the seal's own refusal), the act is of the block's wall (JG1294) and its leaf is one the block wrote in its actions table
    /// (the seal's own refusal).
    ///
    /// # Errors
    /// `DeclaringBlockHeadNotItsFields`; `Seal` with `HeadSignatureRefused`, `ProofTableNotInBlock`, `ProofSizeNotTheBlocks`,
    /// `ProofPathLength` or `ProofDoesNotReachRoot`, or the seal's refusal of the head; `DeclaringActNotTheVersion` for an act of
    /// another wall than the block's.
    pub fn proves(&self, sealer: &VerifyingKey) -> Result<&Action<Read>, Rule> {
        if self.block.recomputed().map_err(Rule::Seal)? != self.block.head() {
            return Err(Rule::DeclaringBlockHeadNotItsFields);
        }
        let _published = SignedHead::parse(self.block.wall(), self.block.sequence(), &self.block.head(), &self.signature).map_err(Rule::Seal)?.published(sealer).map_err(Rule::Seal)?;
        if self.action.wall() != self.block.wall() {
            return Err(Rule::DeclaringActNotTheVersion);
        }
        let entry = self.block.entry(&Table::Actions).ok_or(Rule::Seal(seal::refusal::Refusal::ProofTableNotInBlock))?;
        if self.proof.size() != entry.count() {
            return Err(Rule::Seal(seal::refusal::Refusal::ProofSizeNotTheBlocks));
        }
        self.proof.verify(self.action.leaf(), entry.root()).map_err(Rule::Seal)?;
        Ok(&self.action)
    }
}
