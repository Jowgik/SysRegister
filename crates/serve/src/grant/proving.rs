//! The proving of a read, the one door to a reader.

use super::reader::Reader;
use crate::{Front, Opened};
use base::fact::Facts;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::attributes::{LIVE_WALL, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use engine::grant::ReadBy;
use engine::read::Read;
use trigger::claim::Received;
use trigger::key::{KeyEndRow, KeyRow, KeySet};

impl Front {
    /// The read proven, and who it is of: the portal, when its key signed and the wall is a product's; an agent of the wall, when a
    /// current key of the wall signed it, at the front's time (ADR 0005 section 5: a read is a signed read request of a current key
    /// of the wall). An agent of the wall is held to its grants here, once for every route: a key proves who asks, a grant is what it
    /// may ask (design.md E2; founder, 2026-11-26: "everything is gated. that's the privacy, enforced and gated."), so an agent whose
    /// every grant was taken back reaches nothing by any route, though its key stands. A route that lists units holds it to its read
    /// grant's reach beside (`Reader::scope`). An act does not come here: the writer judges its grant, and its refusal is recorded.
    ///
    /// # Errors
    /// The claim's refusals when it names another wall or is too old; the key set's when no key proves it; the node unit's `NotGranted`
    /// when the agent holds no grant of the wall; the database's.
    pub(crate) async fn proven(&self, opened: &Opened, received: &Received) -> Result<Reader, Refusal> {
        let wall = opened.writer.wall();
        crate::admitted(received.claim(), wall)?;
        let (keys, by) = if received.proof().key() == self.portal.id() && self.of_a_product(wall).await? {
            let rows = [KeyRow::new(wall, id::issue(), self.portal.clone(), 0)?];
            let ends: [KeyEndRow; 0] = [];
            (KeySet::of(wall, &rows, &ends)?, ReadBy::Platform)
        } else {
            let walls = self.walls(&opened.environment);
            let rows: Vec<KeyRow<Marked>> = walls.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?).await?;
            let ends: Vec<KeyEndRow<Marked>> = walls.select(&opened.writer, &Read::<KeyEndRow<Marked>>::of()?).await?;
            (KeySet::of(wall, &rows, &ends)?, ReadBy::Agent(received.claim().agent()))
        };
        let _proven = received.clone().verify(&keys, crate::now_micros()?, Facts::None)?;
        match &by {
            ReadBy::Agent(agent) => opened.writer.granted(*agent).await?,
            ReadBy::Platform => {}
        }
        Ok(Reader { writer: opened.writer.clone(), by })
    }

    /// Whether the platform wall states `wall` as a wall of a product: its project wall, its live wall or a developer's sandbox wall.
    /// The platform wall itself is none, and is not read for it.
    async fn of_a_product(&self, wall: Uuid) -> Result<bool, Refusal> {
        if wall == self.platform.wall() {
            return Ok(false);
        }
        for attribute in [PROJECT_WALL, LIVE_WALL, SANDBOX_WALL] {
            if !self.units_stating(attribute, wall).await?.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
