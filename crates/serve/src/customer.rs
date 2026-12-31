//! The customer console's reads of a unit at a time: its statement in a measure, its state at a system time and at a business date.

use crate::acts_page::window::SECOND_LAST;
use crate::grant::Reader as Proven;
use crate::{Front, Opened, Reply};
use action::operation::Operation;
use base::id::{self, Uuid};
use contract::customer::{AsOfAnswer, DatedAnswer, StatementAnswer};
use contract::refusal::Refusal;
use contract::wire;
use engine::grant::ReadScope;
use serde_json::json;
use trigger::claim::Received;

/// One pair of a read's query, read by its key.
#[derive(Debug)]
pub struct Pair {
    key: String,
    value: String,
}

/// The pairs of a query, each value unescaped.
fn pairs(query: Option<&str>) -> Result<Vec<Pair>, Refusal> {
    let Some(asked) = query else { return Ok(Vec::new()) };
    let mut read = Vec::new();
    for pair in asked.split('&') {
        let (key, value) = pair.split_once('=').ok_or(Refusal::QueryValueWrong)?;
        read.push(Pair { key: String::from(key), value: wire::unescaped(value).map_err(|_bad| Refusal::QueryValueWrong)? });
    }
    Ok(read)
}

/// The value of the pair `key`, which the read must carry.
fn needed(pairs: &[Pair], key: &str) -> Result<String, Refusal> {
    for pair in pairs {
        if pair.key == key {
            return Ok(pair.value.clone());
        }
    }
    Err(Refusal::QueryValueWrong)
}

/// The last microsecond of the second `second` names: a period's end is held whole.
fn end_of(second: i64) -> Result<i64, Refusal> {
    second.checked_add(SECOND_LAST).ok_or(Refusal::TimeBeyondRange)
}

impl Front {
    /// The scope of the reader over `unit`, refused when the grant does not reach it.
    async fn reaching(reader: &Proven, unit: Uuid) -> Result<ReadScope, Refusal> {
        let scope = reader.scope(vec![unit]).await?;
        if scope.reaches(unit) {
            Ok(scope)
        } else {
            Err(Refusal::Node(node::refusal::Refusal::NotGranted))
        }
    }

    /// `GET /v1/walls/{wall}/units/{unit}/statement?measure={id}&from={time}&to={time}`: the unit's holding lines in the measure over
    /// the period, both ends held, each with the act that moved it.
    ///
    /// # Errors
    /// The query's refusals; the node unit's `NotGranted`; the statement read's refusals.
    pub(crate) async fn statement(&self, wall: Uuid, unit: Uuid, received: &Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let read = pairs(query)?;
        let measure = id::parse(&needed(&read, "measure")?)?;
        let from = crate::ops::parse_utc(&needed(&read, "from")?)?;
        let to = end_of(crate::ops::parse_utc(&needed(&read, "to")?)?)?;
        let opened: Opened = self.opened(wall).await?;
        let reader = self.proven(&opened, received, &Operation::Read).await?;
        let _scope = Self::reaching(&reader, unit).await?;
        let lines = self.walls(&opened.environment).statement(&opened.writer, unit, measure, from, to).await?;
        Ok(Reply::ok(json!(StatementAnswer::of(unit, measure, from, to, &lines)?)))
    }

    /// `GET /v1/walls/{wall}/units/{unit}/as-of?at={time}`: the unit as it stood at the system time, held to the reader's grant.
    ///
    /// # Errors
    /// The query's refusals; the node unit's `NotGranted`; the as-of read's refusals.
    pub(crate) async fn as_of(&self, wall: Uuid, unit: Uuid, received: &Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let at = end_of(crate::ops::parse_utc(&needed(&pairs(query)?, "at")?)?)?;
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, received, &Operation::Read).await?;
        let scope = Self::reaching(&reader, unit).await?;
        let stood = self.walls(&opened.environment).as_of(&opened.writer, &scope, unit, at).await?;
        let labels = self.labels(&opened).await?;
        Ok(Reply::ok(json!(AsOfAnswer::of(unit, at, &stood, &labels)?)))
    }

    /// `GET /v1/walls/{wall}/units/{unit}/dated?date={time}`: the unit as it stood at the business date, with the proof of its version
    /// under the sealer's heads (`Walls::as_of_date`).
    ///
    /// # Errors
    /// The query's refusals; the node unit's `NotGranted`; the dated read's refusals.
    pub(crate) async fn dated(&self, wall: Uuid, unit: Uuid, received: &Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let date = crate::ops::parse_utc(&needed(&pairs(query)?, "date")?)?;
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, received, &Operation::Read).await?;
        let scope = Self::reaching(&reader, unit).await?;
        let dated = self.walls(&opened.environment).as_of_date(&opened.writer, &scope, unit, date).await?;
        let labels = self.labels(&opened).await?;
        Ok(Reply::ok(json!(DatedAnswer::of(unit, date, &dated, &labels)?)))
    }
}
