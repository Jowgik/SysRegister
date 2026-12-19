//! The route that answers a dump.

use super::through::Through;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::export::{ExportDumpAnswer, Format};
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/exports/{through}`: the wall's dump through the act `through` in the format its query asks for, made
    /// now from the record and kept nowhere: format 1 the dump alone, format 2 the dump and the wall's signed history (`history`).
    ///
    /// # Errors
    /// As `exported`; `StatementMismatch` for an insert whose values do not match its columns; as `history` in format 2.
    pub(crate) async fn export_dump(&self, wall: Uuid, received: Received, through: i64, format: Format) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let export = self.exported(&opened, &received, Through::At(through)).await?;
        let history = match format {
            Format::Tables => None,
            Format::SignedHistory => Some(self.history(&opened, &export).await?),
        };
        let answer = ExportDumpAnswer { wall: export.wall.to_string(), through: export.through, format: format.number(), statements: export.statements()?, history };
        Ok(Reply::ok(json!(answer)))
    }
}
