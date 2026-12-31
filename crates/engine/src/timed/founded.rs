//! The automation agent taken from the founding act, and the administration agent from the act that starts it.

use crate::command::content::Content;
use crate::timed::administration::Administration;
use crate::timed::automation::Automation;
use crate::timed::held::Timed;

impl Timed {
    /// These kinds with the wall's automation agent known, when `content` is the founding act that started one, or its administration
    /// agent known, when `content` is the act that started it: each held once, its one source the act in the record, which replay reads
    /// again (`timed::replay`). Any other content leaves the kinds as they are.
    #[must_use]
    pub(crate) fn founded(&self, content: &Content) -> Self {
        match content.founding() {
            crate::command::Founds::Automated(agent) => Self { automation: Automation::Agent(agent), ..self.clone() },
            crate::command::Founds::Administers(agent) => Self { administration: Administration::Agent(agent), ..self.clone() },
            crate::command::Founds::Wall | crate::command::Founds::Not => self.clone(),
        }
    }
}
