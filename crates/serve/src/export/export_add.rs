//! The route that asks for an export.

use super::through::Through;
use crate::ops::{EmptyBody, ExportAnswer};
use crate::route::{Route, Sent, body};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/exports`: the export of the wall through its last act: the tables its dump holds, each kind's current
    /// rows counted, and the dump's address. Nothing is kept: the id names this answer only, and the dump is made when it is asked.
    ///
    /// # Errors
    /// `BodyNotJson` for a body that is not the empty object; as `exported`.
    pub(crate) async fn export_add(&self, wall: Uuid, received: &Received, body: &Sent<body::ExportAdd>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let EmptyBody::Empty = body.read()?;
        let export = self.exported(&opened, received, Through::Last).await?;
        let answer = ExportAnswer {
            id: id::issue().to_string(),
            made_at: contract::answer::utc_text(crate::now_micros()?)?,
            tables: export.tables()?,
            download: Route::ExportDump { wall: &wall.to_string(), through: &export.through.to_string() }.path(),
        };
        Ok(Reply::ok(json!(answer)))
    }
}
