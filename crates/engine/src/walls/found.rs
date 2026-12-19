//! The founding of a wall.

use crate::command::Command;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::walls::foundation::Foundation;
use crate::writer::{Clock, Writer};
use base::id::Uuid;
use transaction::Header;
use trigger::key::PublicKey;

impl Walls {
    /// Found the wall of `foundation`: its one writer opens, and in one database transaction the wall's first origin key,
    /// `first`, a public key, is written and the founding act, `founding`, the first agent's signed command, is applied. The
    /// founding act passes the gate like every act, by the grant it begins itself (design.md E1 and E2: no act skips the gate;
    /// founder-rulings.md#atoms-and-units, option D: "A unit holds its id and time as private properties set once by the
    /// engine"). The writer and the founding act's outcome are returned.
    ///
    /// # Errors
    /// As `start`; a failure of the engine in the founding leaves nothing, and the writer is closed; `Undoing` with the
    /// founding's failure and `Writer::close`'s when it cannot close.
    pub async fn found(&self, foundation: Foundation, first: PublicKey, founding: Command) -> Result<(Writer, Outcome), Refusal> {
        let Foundation { wall, clock } = foundation;
        self.founded(wall, clock, first, founding).await
    }

    /// Found again, on a database that holds none of it, the wall a recorded transaction `by` belongs to, for a replay
    /// (core-rules.md, bar 2): the wall is the one its header holds, its key is the one the key service already holds for it, and
    /// its first origin key, `first`, is written with the founding act, `founding`, as `found` writes them.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the key service holds no key for the wall; as `start`.
    pub async fn refound(&self, by: &Header<crate::cause::Cause, base::mark::Read>, clock: Clock, first: PublicKey, founding: Command) -> Result<(Writer, Outcome), Refusal> {
        self.founded(by.wall(), clock, first, founding).await
    }

    /// The wall's writer started, its first key and its founding act written in one database transaction; the writer is
    /// closed and forgotten when that fails.
    async fn founded(&self, wall: Uuid, clock: Clock, first: PublicKey, founding: Command) -> Result<(Writer, Outcome), Refusal> {
        let writer = self.start(wall, clock).await?;
        match writer.found_with(first, founding).await {
            Ok(outcome) => Ok((writer, outcome)),
            Err(failure) => {
                let _gone = self.open.lock().await.remove(&wall);
                // A writer that cannot close adds its refusal to the founding's; one that closes leaves the founding's own.
                match writer.close().await {
                    Ok(_unheard) => Err(failure),
                    Err(unclosed) => Err(Refusal::undoing(failure, unclosed)),
                }
            }
        }
    }
}
