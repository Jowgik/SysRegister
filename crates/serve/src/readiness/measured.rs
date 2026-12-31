//! The measuring of one run's six checks.

use super::answers::Answers;
use super::carried_build::CarriedBuild;
use super::checked::Checked;
use super::realized::Realized;
use super::resent::Resent;
use crate::ops::CheckAnswer;
use crate::{Front, Opened};
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use engine::recorded::{Entry, Record};
use record::start::Start;
use std::collections::BTreeSet;
use transaction::outcome::Outcome;

impl Front {
    /// The six checks of one readiness run on the sandbox wall `opened`, measuring the kinds at `version`, with `suite_exit` the exit
    /// status of the product's own suite the request names (check 6). A check the engine cannot measure is failed with its reason,
    /// never passed.
    ///
    /// # Errors
    /// The engine's refusals of the record's read, the replay's database and the writer's sends.
    pub(crate) async fn readiness_measured(&self, opened: &Opened, version: i64, suite_exit: Option<i64>) -> Result<Vec<CheckAnswer>, Refusal> {
        let walls = self.walls(&opened.environment);
        let record = Record::read(walls, &opened.writer).await?;
        let mut applied: BTreeSet<Uuid> = BTreeSet::new();
        let mut transactions: Vec<record::start::Under> = Vec::new();
        let mut refused: Vec<Uuid> = Vec::new();
        let mut repeats: Vec<Uuid> = Vec::new();
        for act in record.acts() {
            match act.entry() {
                Entry::Act(header, _kept) => match header.outcome() {
                    Outcome::Applied => {
                        let _new = applied.insert(header.id());
                        transactions.push(header.under().clone());
                    }
                    Outcome::Refused(_cause) => refused.push(header.id()),
                },
                Entry::Repeat(row, _cause, _history) => repeats.push(row.trigger()),
            }
        }
        let facts: Vec<action::fact::Row<'static, Marked>> = walls.select(&opened.writer, &Read::<action::fact::Row<'static, Marked>>::of()?).await?;
        let actions: Vec<action::Row<Marked>> = walls.select(&opened.writer, &Read::<action::Row<Marked>>::of()?).await?;
        let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &Read::<Start<Marked>>::of()?).await?;
        let nodes: Vec<node::Header<Marked>> = walls.select(&opened.writer, &Read::<node::Header<Marked>>::of()?).await?;
        let node_versions: Vec<node::VersionRow<Marked>> = walls.select(&opened.writer, &Read::<node::VersionRow<Marked>>::of()?).await?;
        let triggers: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &Read::<trigger::Row<'static, Marked>>::of()?).await?;
        let begun: BTreeSet<Uuid> = node_versions
            .iter()
            .filter(|row| row.version() == record::version::FIRST && applied.contains(&row.tx()))
            .map(node::VersionRow::<Marked>::node)
            .collect();
        let realized = Realized {
            starts: starts.iter().filter(|row| applied.contains(&row.tx())).map(|row| row.under().clone()).collect(),
            nodes: nodes.iter().filter(|row| begun.contains(&row.id())).map(|row| row.under().clone()).collect(),
            actions: actions.iter().filter(|row| applied.contains(&row.transaction())).map(|row| row.under().clone()).collect(),
            transactions,
            triggers: triggers.iter().filter(|row| applied.contains(&row.transaction())).map(|row| row.under().clone()).collect(),
        };
        let built = Self::carried_build(opened, &facts, &actions)?;
        let (contract, held) = match built {
            CarriedBuild::Built(rows, kinds) => {
                let count = rows.len();
                (Checked::Passed(format!("The contract builds for {count} carried kind version(s).")), Some((rows, kinds)))
            }
            CarriedBuild::Refused(words) => (Checked::Failed(words), None),
        };
        let every_kind = realized.kinds_measured(held.as_ref(), version);
        let resent = Resent::latest(&record)?;
        let answers = match &resent {
            Some(one) => {
                let first = opened.writer.apply(one.command.clone()).await?;
                let second = opened.writer.apply(one.command.clone()).await?;
                Some(Answers { first, second })
            }
            None => None,
        };
        let replay_record = Record::read(walls, &opened.writer).await?;
        let twice = Resent::measured(resent.as_ref(), answers.as_ref(), &replay_record);
        let replay = id::issue();
        let url = crate::replay_url(&self.sandbox_url, replay)?;
        crate::Replica::Made.at(url.clone()).await?;
        let checked = self.rerun(&url, replay, replay_record).await;
        let gone = crate::Replica::Gone.at(url).await;
        gone?;
        let (acts, findings) = checked?;
        let replays = if findings.is_empty() {
            Checked::Passed(format!("The {acts} stored act(s) replay on a fresh sandbox wall with no difference."))
        } else {
            let count = findings.len();
            Checked::Failed(format!("Replay found {count} difference(s)."))
        };
        let answered_once = if refused.is_empty() {
            Checked::Failed(String::from("No refusal was recorded, so this check did not hold."))
        } else if repeats.is_empty() {
            let count = refused.len();
            Checked::Passed(format!("{count} refusal(s) were answered and no refusal was repeated."))
        } else {
            let count = repeats.len();
            Checked::Failed(format!("{count} repeated refusal(s) were recorded."))
        };
        Ok(vec![replays.answer(1), contract.answer(2), every_kind.answer(3), twice.answer(4), answered_once.answer(5), Self::suite_measured(suite_exit).answer(6)])
    }
}
