//! Check 4, a command sent twice is answered once.

use super::answers::Answers;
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
    pub(super) fn measured(resent: Option<&Self>, answers: Option<&Answers>, after: &Record) -> (bool, String) {
        let (Some(sent), Some(answered)) = (resent, answers) else {
            return (false, String::from("The sandbox wall holds no act an origin signed, so no command could be sent twice."));
        };
        let (transaction, trigger) = (sent.transaction, sent.trigger);
        let mut acts = 0_usize;
        let mut repeats = 0_usize;
        for act in after.acts() {
            match act.entry() {
                Entry::Act(header, _kept) => {
                    if header.trigger() == trigger {
                        acts = acts.saturating_add(1);
                    }
                }
                Entry::Repeat(row, _cause) => {
                    if row.trigger() == trigger {
                        repeats = repeats.saturating_add(1);
                    }
                }
            }
        }
        if answered.first != answered.second {
            (false, format!("The act {transaction} sent twice by its trigger {trigger} was answered two different ways."))
        } else if !sent.answers(&answered.first) {
            (false, format!("The act {transaction} sent again by its trigger {trigger} was not answered with its recorded outcome."))
        } else if acts != 1 || repeats != 0 {
            (false, format!("The wall holds {acts} act(s) and {repeats} repeat(s) for the trigger {trigger}, where one act is held."))
        } else {
            (true, format!("The act {transaction} was sent twice by its trigger {trigger}: both answers are its recorded outcome, and the wall holds one act for it."))
        }
    }
}
