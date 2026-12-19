//! What the caller's task made of a command's trigger.

use trigger::claim::Checked;
use trigger::refusal::Refusal as TriggerRefusal;

/// What the caller's task made of a command's trigger before the writer's line: its signature checked, or refused, against the key
/// its proof names (`Checked`); refused at a step that depends on the command alone (`Refused`); or no check made, so the writer
/// proves the trigger whole and refuses it there with the cause it has (`Whole`): a trigger the writer started, or one whose signed
/// hash is not the command's.
#[derive(Debug, Clone)]
pub enum Precheck {
    /// The signature was checked where the command arrived; the writer holds it to the wall's keys and time.
    Checked(Box<Checked>),
    /// No check was made; the writer proves the trigger whole.
    Whole,
    /// The command's hash cannot be made, or its trigger cannot be made from it: the first refusal of the whole proof, met where
    /// the command arrived.
    Refused(TriggerRefusal),
}
