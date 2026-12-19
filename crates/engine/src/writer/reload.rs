//! Reads the wall again from the rows the audit vouches for.

use super::applying::{Applying, Reading};
use crate::memory::Memory;
use crate::refusal::Refusal;
use crate::sealing::held::{self, Audited, HeldUnit};
use crate::store::Work;
use seal::publish::Publication;
use trigger::key::KeySet;

impl Applying {
    /// The wall's memory and origin keys, read from the rows the audit vouches for: the one place a writer's memory is read from.
    /// The wall is audited first (every row's tag, and the seal against the last head the sealer signed); the units, nodes and
    /// origin keys a failing act touched are held out, and the memory and keys are read around every row whose tag fails, with no
    /// holding of a unit held out and no key held out (design.md E4, section 11). A writer never decides from a row the seal does
    /// not vouch for.
    pub(super) async fn reload(&mut self) -> Result<(), Refusal> {
        let publication = self.anchor.heads().latest(self.wall).await?.publication(self.anchor.key())?;
        let mut work = Work::begin_around(&self.pool, self.wall, &self.keys).await?;
        let loaded = Self::loaded(&mut work, &publication).await;
        let (audited, mut memory, origin) = work.ended(loaded).await?;
        memory.apply_versions(audited.versions())?;
        self.memory = memory;
        let hold_changed = self.held.keys().ne(audited.held().keys()) || &self.failing != audited.acts();
        self.held = audited.held().clone();
        self.failing = audited.acts().clone();
        self.reading = match audited.tags() {
            held::Tags::Fail => Reading::AroundFailing,
            held::Tags::Hold => Reading::Whole,
        };
        self.keep_origin(origin);
        // A kind of trigger is held out with its unit and restored with it: the kinds are read again when the hold changes.
        if hold_changed {
            self.timed = self.recorded_kinds().await?;
        }
        Ok(())
    }

    /// The wall's seal tip and scheduled-kind fired view read again after a failed batch, so the next sheet seals after the block
    /// another writer committed and no due lease already in the record fires again.
    pub(super) async fn refresh_tip(&mut self) -> Result<(), Refusal> {
        let mut work = Work::begin_around(&self.pool, self.wall, &self.keys).await?;
        let resumed = work.resume(self.anchor.heads(), self.anchor.key()).await;
        work.rollback().await?;
        self.tip = resumed?;
        self.timed = self.recorded_kinds().await?;
        Ok(())
    }

    /// The audit of the wall, then its memory and origin keys around what it holds out, all in `work`.
    async fn loaded(work: &mut Work, publication: &Publication) -> Result<(Audited, Memory, KeySet), Refusal> {
        let audited = work.audit(publication).await?;
        let memory = Memory::load(work, audited.held(), audited.acts()).await?;
        let origin = memory.origin_keys(work.wall())?;
        Ok((audited, memory, origin))
    }

    /// The wall read again and audited: the units still held out.
    pub(super) async fn restore(&mut self) -> Result<Vec<HeldUnit>, Refusal> {
        self.reload().await?;
        Ok(self.held.values().cloned().collect())
    }

    /// A result of a write, with the wall read again and audited whatever came of it: a row failing its tag holds out the units
    /// it touches, and the wall goes on (design.md section 11).
    pub(super) async fn watched<T>(&mut self, result: Result<T, Refusal>) -> Result<T, Refusal> {
        self.reload().await?;
        result
    }
}
