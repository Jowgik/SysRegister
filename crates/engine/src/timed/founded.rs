//! The automation agent taken from the founding act.

use crate::command::content::Content;
use crate::timed::automation::Automation;
use crate::timed::held::Timed;

impl Timed {
    /// These kinds with the wall's automation agent known, when `content` is the founding act that started one: held once, the one
    /// source of it is the founding act in the record. Any other content leaves the kinds as they are.
    #[must_use]
    pub(crate) fn founded(&self, content: &Content) -> Self {
        match content.founding() {
            crate::command::Founds::Automated(agent) => Self { automation: Automation::Agent(agent), ..self.clone() },
            crate::command::Founds::Wall | crate::command::Founds::Not => self.clone(),
        }
    }
}
