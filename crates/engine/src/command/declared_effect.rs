//! What the declarations of a content do to the record.

use crate::command::content::Content;

impl Content {
    /// What the declarations of the content do to the record (rule 1): a fact, a measure or an end declared is a change, as a
    /// declaration is made "by a transaction"; a command that declares nothing changes nothing here. Asked of the command, so it is
    /// known before the transaction exists: each declaration and each end makes a row or refuses the act.
    #[must_use]
    pub(crate) fn declared_effect(&self) -> record::effect::Effect {
        if self.declarations().is_empty() && self.endings().is_empty() {
            record::effect::Effect::Nothing
        } else {
            record::effect::Effect::Changes
        }
    }
}
