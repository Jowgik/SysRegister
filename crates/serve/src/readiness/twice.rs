//! Check 4, a command sent twice is answered once.

use super::answers::Answers;
use super::checked::Checked;
use super::resent::Resent;
use engine::outcome::Outcome as Answered;
use engine::recorded::{Entry, Record};

impl Resent {
    /// Whether `answer` is the outcome the record holds for this act: its transaction, applied or refused as recorded. A repeat or
    /// an unproven trigger is no answer of the act.
    fn answers(&self, answer: &Answered) -> bool {
        match answer {
            Answered::Applied(done) => done.transaction() == self.transaction,
            Answered::Refused(done) => done.transaction() == self.transaction,
            Answered::Repeated(_repeat) => false,
            Answered::Unproven(_refusal) => false,
        }
    }

    /// Check 4's outcome and words, from the command sent, its two answers and the record read after them.
    pub(super) fn measured(resent: Option<&Self>, answers: Option<&Answers>, after: &Record) -> Checked {
        let (Some(sent), Some(answered)) = (resent, answers) else {
            return Checked::Failed(String::from("The sandbox wall holds no act an origin signed, so no command could be sent twice."));
        };
        let (transaction, trigger) = (sent.transaction, sent.trigger);
        let acts = after
            .acts()
            .iter()
            .filter(|act| match act.entry() {
                Entry::Act(header, _kept) => header.trigger() == trigger,
                Entry::Repeat(_row, _cause, _history) => false,
            })
            .count();
        let repeats = after
            .acts()
            .iter()
            .filter(|act| match act.entry() {
                Entry::Act(_header, _kept) => false,
                Entry::Repeat(row, _cause, _history) => row.trigger() == trigger,
            })
            .count();
        if answered.first != answered.second {
            Checked::Failed(format!("The act {transaction} sent twice by its trigger {trigger} was answered two different ways."))
        } else if !sent.answers(&answered.first) {
            Checked::Failed(format!("The act {transaction} sent again by its trigger {trigger} was not answered with its recorded outcome."))
        } else if acts != 1 || repeats != 0 {
            Checked::Failed(format!("The wall holds {acts} act(s) and {repeats} repeat(s) for the trigger {trigger}, where one act is held."))
        } else {
            Checked::Passed(format!("The act {transaction} was sent twice by its trigger {trigger}: both answers are its recorded outcome, and the wall holds one act for it."))
        }
    }
}
