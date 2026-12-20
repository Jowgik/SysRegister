//! The route that reads a page of acts.

use super::cursor::Cursor;
use super::outcome_shown::shown_outcome;
use super::query::ActsQuery;
use crate::{Front, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::acts::{ActRowAnswer, ActsAnswer};
use contract::refusal::Refusal;
use engine::cause::Cause;
use engine::paged::Since;
use engine::read::Read;
use engine::sealing::Sealed;
use serde_json::json;
use std::collections::BTreeMap;
use store::stored::Cell;
use transaction::Header;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/acts`: one page of the wall's acts, newest first, held to the query's filters.
    pub(crate) async fn acts_page(&self, wall: Uuid, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, &received).await?;
        let asked = ActsQuery::parse(query, wall)?;
        let walls = self.walls(&opened.environment);
        let size = usize::try_from(asked.limit).map_err(|_outside| Refusal::QueryLimitOutside)?;
        // Each read asks one block more than the page holds, so whether the wall goes on is read, not guessed.
        let wanted = u64::try_from(asked.limit).map_err(|_outside| Refusal::QueryLimitOutside)?.checked_add(1).ok_or(Refusal::QueryLimitOutside)?;
        let mut since = match &asked.after {
            Some(cursor) => cursor.since(),
            None => Since::Newest,
        };
        let mut acts: Vec<(i64, Uuid, ActRowAnswer)> = Vec::new();
        let mut more = false;
        'pages: loop {
            let blocks = walls.blocks_page(&opened.writer, since, wanted).await?;
            let ended = u64::try_from(blocks.len()).map_err(|_outside| Refusal::QueryLimitOutside)? < wanted;
            let mut placed: Vec<(i64, Uuid)> = Vec::with_capacity(blocks.len());
            for block in &blocks {
                match block.sealed() {
                    Sealed::Act(transaction) => placed.push((block.sequence(), transaction)),
                    Sealed::Repeat(_trigger) => {}
                }
            }
            let headers: BTreeMap<Uuid, Header<Cause, Marked>> = if placed.is_empty() {
                BTreeMap::new()
            } else {
                let named = Read::<Header<Cause, Marked>>::of()?.among(store::transaction::Column::Id, placed.iter().map(|(_sequence, transaction)| Cell::Id(*transaction)).collect());
                walls.select(&opened.writer, &named).await?.into_iter().map(|header: Header<Cause, Marked>| (header.id(), header)).collect()
            };
            let mut agents: BTreeMap<Uuid, Uuid> = BTreeMap::new();
            if !headers.is_empty() {
                let named = Read::<trigger::Row<'static, Marked>>::of()?.among(store::trigger::Column::Id, headers.values().map(|header| Cell::Id(header.trigger())).collect());
                let rows: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &named).await?;
                for row in rows {
                    let _earlier = agents.insert(row.id(), row.claim().agent());
                }
            }
            for (sequence, transaction) in &placed {
                let header = headers.get(transaction).ok_or(Refusal::TransactionUnknown)?;
                let agent = *agents.get(&header.trigger()).ok_or(Refusal::TransactionUnknown)?;
                if let Some(wanted_agent) = asked.agent && agent != wanted_agent {
                    continue;
                }
                let (outcome, code, words, next) = shown_outcome(header);
                if let Some(wanted_code) = &asked.code {
                    match &code {
                        Some(held) if held == wanted_code => {}
                        Some(_other) => continue,
                        None => continue,
                    }
                }
                if !asked.in_window(header.time())? {
                    continue;
                }
                if acts.len() >= size {
                    more = true;
                    break 'pages;
                }
                let row = ActRowAnswer { id: header.id().to_string(), at: contract::answer::utc_text(header.time())?, agent: agent.to_string(), outcome, code, words, next, operation: None, operations: Vec::new(), called: None };
                acts.push((*sequence, *transaction, row));
            }
            match blocks.last() {
                Some(last) if !ended => since = Since::Below(last.sequence()),
                Some(_) | None => break,
            }
        }
        let next = match (more, acts.last()) {
            (true, Some((sequence, _transaction, _row))) => Cursor::after_page(wall, *sequence).text()?,
            (true, None) | (false, _) => String::new(),
        };
        // What each act of the page called is read for the acts the page shows, never for one a filter left out.
        let shown: Vec<Uuid> = acts.iter().map(|(_sequence, transaction, _row)| *transaction).collect();
        let mut called = self.called(&opened, &shown).await?;
        let mut rows = Vec::with_capacity(acts.len());
        for (_sequence, transaction, mut row) in acts {
            if let Some(named) = called.remove(&transaction) {
                (row.operation, row.operations, row.called) = (named.operation, named.operations, named.kind);
            }
            rows.push(row);
        }
        Ok(Reply::ok(json!(ActsAnswer { acts: rows, next })))
    }
}
