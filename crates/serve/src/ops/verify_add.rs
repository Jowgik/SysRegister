//! The route that checks a subject against the wall's sealed head.

use super::verify_bodies::VerifyAnswer;
use crate::route::{Sent, body};
use crate::{Front, Reply};
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use contract::wire::base64;
use engine::read::Read;
use engine::recorded::Entry;
use engine::refusal::Refusal as EngineRefusal;
use record::start::Start;
use seal::head::Anchored;
use seal::publish::Publication;
use seal::tip::Last;
use serde_json::json;
use store::stored::Cell;
use trigger::claim::Received;

impl Front {
    /// `POST /v1/walls/{wall}/verify`: a record or an act checked against the wall's sealed head and verified rows.
    pub(crate) async fn verify_add(&self, wall: Uuid, received: &Received, body: &Sent<body::VerifyAdd>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let asked = body.read()?;
        let kind = if asked.kind == "record" {
            "record"
        } else if asked.kind == "act" {
            "act"
        } else {
            return Err(Refusal::QueryValueWrong);
        };
        let subject = id::parse(&asked.id)?;
        let walls = self.walls(&opened.environment);
        let (sequence, stored_head, chain_intact) = match walls.last_of(&opened.writer).await {
            Ok(Last::Nothing) => return Err(Refusal::HeadUnknown),
            Ok(Last::Sealed { sequence, head }) => (sequence, head, true),
            Err(EngineRefusal::ChainNotIntact(_report)) => {
                let chain = walls.stored_chain(&opened.writer).await?;
                match chain.last() {
                    Last::Nothing => return Err(Refusal::HeadUnknown),
                    Last::Sealed { sequence, head } => (sequence, head, false),
                }
            }
            Err(other) => return Err(Refusal::from(other)),
        };
        let Anchored::Latest(signed) = walls.signed_head(&opened.writer, sequence).await? else {
            return Err(Refusal::HeadUnknown);
        };
        let sealed_head = signed.head().head();
        let head_matches = sealed_head == stored_head;
        // The blocks were held to their signed head above; the log of refusal units is held to its own here.
        let report = walls.verify_logged(&opened.writer, &Publication::Nothing).await?;
        let finding_count = report.findings().len();
        let record = engine::recorded::Record::read(walls, &opened.writer).await?;
        let mut sealed_at: Option<i64> = None;
        for act in record.acts() {
            if act.sequence() == sequence {
                match act.entry() {
                    Entry::Act(header, _kept) => sealed_at = Some(header.time()),
                    Entry::Repeat(row, _cause, _history) => sealed_at = Some(row.time()),
                }
            }
        }
        let time = sealed_at.ok_or(Refusal::TransactionUnknown)?;
        let clean = chain_intact && finding_count == 0 && head_matches;
        let mut present = false;
        if kind == "record" {
            let asked = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Unit, Cell::Id(subject));
            let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &asked).await?;
            present = !starts.is_empty();
        } else {
            for act in record.acts() {
                if let Entry::Act(header, _kept) = act.entry() && header.id() == subject {
                    present = true;
                    break;
                }
            }
        }
        let holds = clean && present;
        let words = if !chain_intact {
            String::from("The wall's stored chain does not hold together against the sealed head.")
        } else if !head_matches {
            String::from("The stored chain's head differs from the signed head.")
        } else if finding_count > 0 {
            format!("The wall's sealed record has {finding_count} finding(s).")
        } else if !present {
            format!("The wall holds no {kind} of this id under its sealed head.")
        } else {
            format!("The {kind} is under the wall's sealed head.")
        };
        let answer = VerifyAnswer {
            kind: String::from(kind),
            id: asked.id,
            head_sealed_at: contract::answer::utc_text(time)?,
            head_root: base64(&sealed_head),
            holds,
            words,
        };
        Ok(Reply::ok(json!(answer)))
    }
}
