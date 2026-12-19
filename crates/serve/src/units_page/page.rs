//! The route that reads a page of a kind's units.

use super::asked::UnitsAsked;
use super::cursor::Cursor;
use crate::query::unkeyed;
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::units::UnitsPageAnswer;
use record::start::Start;
use serde_json::json;
use store::keyed::page::{After, Page, Place};
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/units?kind={name}&limit={n}&after={cursor}`: one page of the kind's units the read grant reaches.
    pub(crate) async fn units_page(&self, wall: Uuid, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, &received).await?;
        let asked = UnitsAsked::parse(query)?;
        let _version = self.carriages(&opened).await?.in_force(wall)?.in_force(&asked.kind).ok_or(Refusal::KindUnknown)?;
        let mut after: Option<Uuid> = match &asked.after {
            Some(text) => Some(Cursor::read(text, wall, &asked.kind)?.unit),
            None => None,
        };
        // The page asks one unit more than the limit, so whether a next page exists is read, not guessed.
        let want = u64::try_from(asked.limit).map_err(|_outside| Refusal::QueryLimitOutside)?.checked_add(1).ok_or(Refusal::QueryLimitOutside)?;
        let page = Page::of(wall, &asked.kind, want).map_err(unkeyed)?;
        let scope = reader.scope(Vec::new()).await?;
        let walls = self.walls(&opened.environment);
        let mut listed: Vec<Start<Marked>> = Vec::new();
        while scope.holds() {
            let this = match after {
                Some(unit) => page.clone().after(After::at(Place::Lacking, unit)),
                None => page.clone(),
            };
            let mut read: Vec<Start<Marked>> = Vec::new();
            for step in this.steps().map_err(unkeyed)? {
                let short = want.checked_sub(u64::try_from(read.len()).map_err(|_outside| Refusal::QueryLimitOutside)?).ok_or(Refusal::QueryLimitOutside)?;
                if short == 0 {
                    break;
                }
                read.extend(walls.keyed_step(&opened.writer, &this, &step, short).await?);
            }
            let ended = u64::try_from(read.len()).map_err(|_outside| Refusal::QueryLimitOutside)? < want;
            let last = read.last().map(Start::unit);
            if scope.reaches_wall() {
                listed.extend(read);
            } else {
                let own = reader.scope(read.iter().map(Start::unit).collect()).await?;
                listed.extend(read.into_iter().filter(|start| own.reaches(start.unit())));
            }
            let full = u64::try_from(listed.len()).map_err(|_outside| Refusal::QueryLimitOutside)? >= want;
            match last {
                Some(unit) if !ended && !full => after = Some(unit),
                Some(_) | None => break,
            }
        }
        let size = usize::try_from(asked.limit).map_err(|_outside| Refusal::QueryLimitOutside)?;
        let more = listed.len() > size;
        listed.truncate(size);
        let next = match (more, listed.last()) {
            (true, Some(start)) => Cursor::after_page(wall, asked.kind.clone(), start.unit()).text()?,
            (true, None) | (false, _) => String::new(),
        };
        let acts: Vec<Uuid> = listed.iter().map(Start::tx).collect();
        let units = contract::answer::UnitAnswer::started(&listed, &walls.transaction_times(&opened.writer, &acts).await?)?;
        Ok(Reply::ok(json!(UnitsPageAnswer { kind: asked.kind, units, next })))
    }
}
