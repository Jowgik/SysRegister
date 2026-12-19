//! The query route.

use super::answer::QueriedAnswer;
use super::cursor::Cursor;
use super::condition::Tests;
use super::described::{described, described_open};
use super::keyed::{place, unkeyed};
use super::read::QueryRead;
use super::scalar::Scalar;
use crate::{Front, Reply};
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::names::Names;
use contract::refusal::Refusal;
use contract::wire::{self, Asked, base64};
use record::start::Start;
use serde_json::json;
use std::collections::BTreeSet;
use store::keyed::page::{After, Direction, Filter as KeyFilter, Page, Sort};

/// The most units one page holds, and the page's size when a query names none.
const MOST: i64 = 100;

impl Front {
    /// `GET /v1/walls/{wall}/units?kind={name}&query={json}`: one page of the kind's units that meet the conditions, in the order asked.
    pub(crate) async fn units_queried(&self, wall: Uuid, asked: QueryRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, &asked.received).await?;
        let limit = match asked.body.limit {
            Some(stated) => stated,
            None => MOST,
        };
        if !(1..=MOST).contains(&limit) {
            return Err(Refusal::QueryLimitOutside);
        }
        let carriages = self.carriages(&opened).await?;
        let in_force = carriages.in_force(wall)?;
        let held = in_force.in_force(&asked.kind).ok_or(Refusal::KindUnknown)?;
        let marks = described(held);
        let standing = self.standing(&opened).await?;
        let known: BTreeSet<Uuid> = standing.keys().copied().collect();
        let names = Names::of(id::parse(&asked.body.project)?);
        let Tests { keyed: tests, contained } = Self::tests_of(&asked, names.clone(), &known, &standing, held)?;
        // The order, when the query names one: the store's sort of the fact, and the fact, whose value a cursor stands on.
        let order: Option<(Sort, Uuid)> = match &asked.body.order {
            Some(asked_order) => {
                let attribute = names.resolve(&asked_order.fact, &known).map_err(Refusal::Definitions)?;
                described_open(marks, attribute)?;
                let fact_type = standing.get(&attribute).ok_or(Refusal::QueryFactNotInKind)?.limits().fact_type();
                let direction = if asked_order.desc == Some(true) { Direction::Falling } else { Direction::Rising };
                Some((Sort::of(attribute, fact_type, direction).map_err(unkeyed)?, attribute))
            }
            None => None,
        };
        let fingerprint = base64(&Asked::Query.listing(wall, &[asked.kind.clone(), json!({"where": asked.body.conditions, "order": asked.body.order}).to_string()])?);
        // The page asks one row more than the limit, so whether a next page exists is read, not guessed.
        let want = u64::try_from(limit).map_err(|_outside| Refusal::QueryLimitOutside)?.checked_add(1).ok_or(Refusal::QueryLimitOutside)?;
        let mut page = Page::of(wall, &asked.kind, want).map_err(unkeyed)?;
        for (attribute, test) in &tests {
            page = page.filtered(KeyFilter::of(*attribute, test.keyed()?));
        }
        if let Some((sort, _attribute)) = &order {
            page = page.sorted(sort.clone());
        }
        let mut after: Option<(Option<Scalar>, Uuid)> = match &asked.body.after {
            Some(text) => {
                let cursor: Cursor = serde_json::from_slice(&wire::bytes(text).map_err(|_unread| Refusal::QueryCursorUnread)?).map_err(|_unread| Refusal::QueryCursorUnread)?;
                if cursor.query != fingerprint {
                    return Err(Refusal::QueryCursorUnread);
                }
                Some((cursor.value, id::parse(&cursor.unit).map_err(|_unread| Refusal::QueryCursorUnread)?))
            }
            None => None,
        };
        // Each listed unit is held to the read grant's reach: a grant that reaches the wall lists every unit the page reads; one that
        // reaches the agent's own units checks each unit read, and the page reads on from its last row until it is full or the kind ends.
        let scope = reader.scope(Vec::new()).await?;
        let walls = self.walls(&opened.environment);
        let mut listed: Vec<Start<Marked>> = Vec::new();
        while scope.holds() {
            let this = match &after {
                Some((value, unit)) => page.clone().after(After::at(place(value.as_ref()), *unit)),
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
            let read = self.holding(&opened, read, &contained).await?;
            if scope.reaches_wall() {
                listed.extend(read);
            } else {
                let own = reader.scope(read.iter().map(Start::unit).collect()).await?;
                listed.extend(read.into_iter().filter(|start| own.reaches(start.unit())));
            }
            let full = u64::try_from(listed.len()).map_err(|_outside| Refusal::QueryLimitOutside)? >= want;
            match last {
                Some(unit) if !ended && !full => after = Some((self.ordered_value(&opened, order.as_ref(), unit).await?, unit)),
                Some(_) | None => break,
            }
        }
        let size = usize::try_from(limit).map_err(|_outside| Refusal::QueryLimitOutside)?;
        let more = listed.len() > size;
        listed.truncate(size);
        let next = match (more, listed.last()) {
            (true, Some(start)) => {
                let value = self.ordered_value(&opened, order.as_ref(), start.unit()).await?;
                base64(&serde_json::to_vec(&Cursor { query: fingerprint, value, unit: start.unit().to_string() }).map_err(|_unwritten| Refusal::QueryCursorUnread)?)
            }
            (true, None) | (false, _) => String::new(),
        };
        let acts: Vec<Uuid> = listed.iter().map(Start::tx).collect();
        let units = contract::answer::UnitAnswer::started(&listed, &walls.transaction_times(&opened.writer, &acts).await?)?;
        Ok(Reply::ok(json!(QueriedAnswer { kind: asked.kind, units, next })))
    }
}
