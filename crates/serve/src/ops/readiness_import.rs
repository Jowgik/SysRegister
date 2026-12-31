//! Imports readiness runs left in the retired `<SREG_PRODUCT_DIR>/service/readiness-runs.jsonl` file into the kept
//! `readiness_runs` table once at front start; a row already in the table by id is not appended again.

use super::readiness_bodies::CheckAnswer;
use super::stored_run::StoredRun;
use super::utc::parse_utc;
use crate::Front;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::service::{LineFault, Refusal as ServiceRefusal};
use serde::Deserialize;
use serde_json::error::Category;
use std::collections::BTreeSet;

/// The retired file under the product folder's `service` folder.
const READINESS_FILE: &str = "readiness-runs.jsonl";

/// One line of the retired file, as the old store wrote it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoneRun {
    wall: String,
    id: String,
    version: i64,
    opened_at: String,
    closed_at: Option<String>,
    checks: Vec<CheckAnswer>,
}

impl Front {
    /// Reads the retired readiness-run file, when a product folder is set and the file exists, and appends each run the
    /// table does not already hold to the sandbox database's `readiness_runs` table.
    ///
    /// # Errors
    /// `Service(FileUnread)` when the file cannot be read; `Service(LineUnread)` for a line that is not a `GoneRun` or holds a
    /// bad id or time; the table's database refusals.
    pub(crate) async fn readiness_imported(&self) -> Result<(), Refusal> {
        let Some(dir) = &self.product_dir else { return Ok(()) };
        let path = dir.join("service").join(READINESS_FILE);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(absent) if absent.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(failed) => return Err(Refusal::Service(ServiceRefusal::FileUnread(failed.kind()))),
        };
        let existing: Vec<StoredRun> = self.readiness.every().await?;
        let mut held: BTreeSet<(Uuid, Uuid)> = existing.iter().map(|run| (run.wall, run.id)).collect();
        for (at, line) in (1_usize..).zip(text.lines()) {
            if line.trim().is_empty() {
                continue;
            }
            let bad = |category: Category| Refusal::Service(ServiceRefusal::LineUnread(LineFault::new(at, category)));
            let gone: GoneRun = serde_json::from_str(line).map_err(|failed| bad(failed.classify()))?;
            let wall = id::parse(&gone.wall).map_err(|_bad| bad(Category::Data))?;
            let id = id::parse(&gone.id).map_err(|_bad| bad(Category::Data))?;
            let opened_at = parse_utc(&gone.opened_at).map_err(|_bad| bad(Category::Data))?;
            let Some(closed_text) = gone.closed_at else {
                return Err(bad(Category::Data));
            };
            let closed_at = parse_utc(&closed_text).map_err(|_bad| bad(Category::Data))?;
            if !held.insert((wall, id)) {
                continue;
            }
            let run = StoredRun { wall, id, version: gone.version, opened_at, closed_at, checks: gone.checks };
            self.readiness.append(&run).await?;
        }
        Ok(())
    }
}

