//! The route that reads a transaction's outcome.

use super::answers::OutcomeAnswer;
use crate::came::Came;
use crate::grants::GrantAnswer;
use crate::ops::SaidWords;
use crate::{Front, Opened, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::whole::{ActFactAnswer, CallAnswer, ChangedAnswer, JoinedAnswer, MovedAnswer, level_word, operation_word, sealing_block, sole_operation};
use contract::wire::{Read as SignedRead, base64};
use engine::read::{ActNode, ActWhole, Read, Recorded};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::KeyRow;
use trigger::source::Source;
use transaction::outcome::Outcome;

impl Front {
    /// `GET /v1/walls/{wall}/outcomes/{transaction}`: the transaction's outcome as the record holds it, whole (`Walls::act_whole`), with the
    /// agent its trigger names (bar 10: the agent is read through the trigger, never copied). A fact's value is shown as its row holds
    /// it, so a sensitive one stays ciphertext for every reader (design.md section 10). What the act called and the grant it used are the
    /// whole wall's to know, so a reader whose read grant does not reach the wall is told they are left out (`narrowed`), and is shown
    /// only the records its grant reaches and, of those, only the facts it reads. Every statement names the transaction or a row it names,
    /// so its cost is the act's size, which the act ceiling bounds, and never the wall's.
    pub(crate) async fn outcome(&self, wall: Uuid, read: SignedRead) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let reader = self.proven(&opened, read.received(), &action::operation::Operation::Read).await?;
        let whole = match self.walls(&opened.environment).act_whole(&opened.writer, read.target()).await? {
            Recorded::Held(whole) => whole,
            Recorded::Unknown => {
                // A reader that holds no read grant is refused before it is told whether the wall holds the transaction.
                let _scope = reader.scope(Vec::new()).await?;
                return Err(Refusal::TransactionUnknown);
            }
        };
        let scope = reader.scope(touched(&whole)).await?;
        let header = whole.header();
        let by = Read::<trigger::Row<'static, Marked>>::of()?.equals(store::trigger::Column::Id, Cell::Id(header.trigger()));
        let triggers: Vec<trigger::Row<'static, Marked>> = self.walls(&opened.environment).select(&opened.writer, &by).await?;
        let trigger = triggers.first().ok_or(Refusal::TransactionUnknown)?;
        let (outcome, code, SaidWords { says, next }) = match header.outcome() {
            Outcome::Applied => (Came::Applied, None, SaidWords::none()),
            Outcome::Refused(cause) => (Came::Refused, Some(String::from(cause.code())), SaidWords::of(&cause.words())),
        };
        let (operations, operation, level) = match whole.node() {
            ActNode::Written(node) => {
                let operations: Vec<String> = node.called().operations().iter().map(|called| String::from(operation_word(called))).collect();
                let operation = sole_operation(&operations);
                (operations, operation, Some(String::from(level_word(&node.level()))))
            }
            ActNode::Unwritten => (Vec::new(), None, None),
        };
        let (key, key_meta) = match trigger.source() {
            Source::Signed(proof) => {
                let walls = self.walls(&opened.environment);
                let mut rows: Vec<KeyRow<Marked>> = walls
                    .select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Id, Cell::Id(proof.key())))
                    .await?;
                walls.with_key_metas(&opened.writer, &mut rows).await?;
                (Some(proof.key().to_string()), rows.into_iter().next().and_then(|row| row.meta().cloned()))
            }
            Source::Caused(_caused) => (None, None),
        };
        let narrowed = !scope.reaches_wall();
        let (call, grants, grant) = if narrowed {
            (None, Vec::new(), None)
        } else {
            let rows = self.grants_used(&opened, whole.node()).await?;
            let grant = if rows.len() == 1 { rows.first().map(GrantAnswer::of) } else { None };
            let grants = rows.iter().map(GrantAnswer::of).collect();
            (Some(self.call_shown(&opened, header.id()).await?), grants, grant)
        };
        let mut changed = Vec::new();
        for made in whole.changed().iter().filter(|made| scope.reaches(made.version().unit())) {
            changed.push(ChangedAnswer::of(made)?);
        }
        Ok(Reply::ok(json!(OutcomeAnswer {
            transaction: header.id().to_string(),
            outcome: String::from(outcome.word()),
            code,
            says,
            next,
            reason: String::from(header.reason()),
            time: header.time(),
            trigger: header.trigger().to_string(),
            agent: trigger.claim().agent().to_string(),
            key,
            key_name: key_meta.as_ref().map(|each| each.name().to_owned()),
            tag: key_meta.as_ref().map(|each| each.tag().word().to_owned()),
            role: key_meta.as_ref().map(|each| each.role().word().to_owned()),
            action: trigger.claim().action().to_string(),
            kind: String::from(header.under().name()),
            kind_version: header.under().version(),
            operation,
            operations,
            level,
            leaf: base64(&header.leaf()),
            block: sealing_block(whole.sealing()),
            changed,
            facts: whole.facts().iter().filter(|row| scope.reads(row.attribute(), row.unit())).map(ActFactAnswer::of).collect(),
            memberships: whole.memberships().iter().filter(|change| scope.reaches(change.member().id())).map(JoinedAnswer::of).collect(),
            moved: whole.holdings().iter().filter(|row| scope.reaches(row.unit())).map(MovedAnswer::of).collect(),
            narrowed,
            call,
            grant,
            grants,
        })))
    }

    /// What the act of `transaction` called, from its stored command read back under the kinds the wall holds in force.
    async fn call_shown(&self, opened: &Opened, transaction: Uuid) -> Result<CallAnswer, Refusal> {
        let kinds = opened.writer.kinds().await?;
        let calls = self.walls(&opened.environment).calls_of(&opened.writer, &[transaction], &kinds).await?;
        Ok(CallAnswer::of(calls.get(&transaction)))
    }

    /// The grant rows the act node `node` records the act used, in ascending node order; empty for an act that used none.
    async fn grants_used(&self, opened: &Opened, node: &ActNode) -> Result<Vec<engine::grant::Row<Marked>>, Refusal> {
        let used = match node {
            ActNode::Written(row) => row.used(),
            ActNode::Unwritten => return Ok(Vec::new()),
        };
        let nodes = used.nodes();
        if nodes.is_empty() {
            return Ok(Vec::new());
        }
        let named = Read::<engine::grant::Row<Marked>>::of()?.among(store::grant::Column::Node, nodes.iter().map(|node| Cell::Id(*node)).collect());
        let rows: Vec<engine::grant::Row<Marked>> = self.walls(&opened.environment).select(&opened.writer, &named).await?;
        let mut by_node: BTreeMap<Uuid, engine::grant::Row<Marked>> = rows.into_iter().map(|row| (row.node(), row)).collect();
        nodes.iter().map(|node| by_node.remove(node).ok_or(Refusal::NodeUnknown)).collect()
    }
}

/// The units an act touched: those it made a version of, stated a fact of, joined or took out, and moved value of.
fn touched(whole: &ActWhole) -> Vec<Uuid> {
    let changed = whole.changed().iter().map(|changed| changed.version().unit());
    let stated = whole.facts().iter().map(record::fact::FactRow::unit);
    let joined = whole.memberships().iter().map(|change| change.member().id());
    let moved = whole.holdings().iter().map(record::value::HoldingRow::unit);
    changed.chain(stated).chain(joined).chain(moved).collect::<BTreeSet<Uuid>>().into_iter().collect()
}
