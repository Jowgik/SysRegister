//! The read of a wall's request log, as the wire shows it.

use super::answers::RequestAnswer;
use crate::Front;
use crate::opened::Opened;
use base::limits::TELEMETRY_LOG_ENTRIES;
use contract::refusal::Refusal;

impl Front {
    /// The latest `TELEMETRY_LOG_ENTRIES` lines of the request log of the open wall `opened`, the newest first, as the wire shows them: read
    /// from the database under that wall's own setting, so a front started again reads them back.
    ///
    /// # Errors
    /// The engine's refusal of the read; `CountBeyondRange` for a count the wire cannot show.
    pub(super) async fn wall_log(&self, opened: &Opened) -> Result<Vec<RequestAnswer>, Refusal> {
        let latest = u64::try_from(TELEMETRY_LOG_ENTRIES).map_err(|_beyond| contract::wire::count::beyond_range())?;
        let lines = self.walls(&opened.environment).request_log(&opened.writer, latest).await?;
        Ok(lines.iter().map(RequestAnswer::from).collect())
    }
}
