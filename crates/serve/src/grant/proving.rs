//! The proving of a read, the one door to a reader.

use super::reader::Reader;
use super::signing::Signing;
use crate::{Front, Opened};
use action::operation::Operation;
use base::fact::Facts;
use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::claim::Received;

impl Front {
    /// The read proven, and who it is of: always an agent of the wall, proven by a current key the wall's own rows hold, at the front's
    /// time (ADR 0005 section 5: a read is a signed read request of a current key of the wall). A read the portal signed for a superuser
    /// is proven first on the platform wall, as the agent its claim names there; then the wall's platform administration agent signs it
    /// again with its own key, and it is proven as that agent (ADR 0017; founder, 2026-12-21: "then C"). A wall that holds no such agent
    /// refuses it, `ReadUnadministered`; there is no other way in. Every agent is held to its grants here, once for every route: a key
    /// proves who asks, a grant is what it may ask (design.md E2; founder, 2026-11-26: "everything is gated. that's the privacy,
    /// enforced and gated."), so an agent whose every grant was taken back reaches nothing by any route, though its key stands. A route
    /// that lists units holds it to its read grant's reach beside (`Reader::scope`). An act does not come here: the writer judges its
    /// grant, and its refusal is recorded.
    ///
    /// `calls` is the operation the route calls, stated by every route and defaulted by none: the role of each key that proves the
    /// request must permit it (design.md 4.5: "An act needs the grant for every operation it calls: one grant for an operation called at
    /// a level, or the grant of each unit primitive a mixed act calls, and no grant stands for another.").
    ///
    /// # Errors
    /// The claim's refusals when it names another wall or is too old; the key set's when no key proves it; the node unit's
    /// `OperationNotInRole` when the key's role does not permit `calls`, and its `NotGranted` when the agent holds no grant of the wall;
    /// `ReadUnadministered` for a portal read of a wall with no administration agent's key; the database's and the key service's.
    pub(crate) async fn proven(&self, opened: &Opened, received: &Received, calls: &Operation) -> Result<Reader, Refusal> {
        let wall = opened.writer.wall();
        let agent = match Signing::of(received, wall, self.portal.id(), self.platform.wall())? {
            Signing::Wall => self.agent_proven(opened, received, calls).await?,
            Signing::Portal(on_platform) => {
                let _superuser = self.agent_proven(&self.opened(self.platform.wall()).await?, &on_platform, calls).await?;
                let administrator = self.administrator_of(wall).await?.ok_or(Refusal::ReadUnadministered)?;
                let seat = self.administrator_seat(opened, &administrator).await?.ok_or(Refusal::ReadUnadministered)?;
                self.agent_proven(opened, &administrator.signs_read(&seat, received.claim())?, calls).await?
            }
        };
        Ok(Reader { writer: opened.writer.clone(), agent })
    }

    /// The agent `received` names, proven by a current key of the wall `opened` from its own rows (`wall_keys`) whose role permits the
    /// operation `calls`, and holding a grant there.
    ///
    /// # Errors
    /// As `proven`.
    async fn agent_proven(&self, opened: &Opened, received: &Received, calls: &Operation) -> Result<Uuid, Refusal> {
        crate::admitted(received.claim(), opened.writer.wall())?;
        let keys = self.wall_keys(opened).await?;
        let _proven = received.clone().verify(&keys, crate::now_micros()?, Facts::None)?;
        if let Some(meta) = keys.named(received.proof().key())?.meta()
            && !engine::grant::role_permits(meta.role(), calls)
        {
            return Err(node::refusal::Refusal::OperationNotInRole.into());
        }
        let agent = received.claim().agent();
        opened.writer.granted(agent).await?;
        Ok(agent)
    }
}
