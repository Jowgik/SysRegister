//! Makes the trigger kind the file writes.

use crate::definitions::{Fault, Refused};
use crate::trigger_def::Trouble;
use crate::trigger_def::failed::Failed;
use crate::trigger_def::made::Made;
use crate::trigger_def::standing::Standing;
use crate::trigger_def::trigger_file::{CallFile, DueFile, OriginFile, TriggerFile};
use base::id::Uuid;
use unit::records::Sensitivity;
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Body;
use unit::triggers::{Call, Due, Origin, Trigger};

impl TriggerFile {
    /// The failure `trouble` at the field `field` of this kind, on the line the text holds it at.
    fn failed(&self, standing: &Standing<'_>, trouble: Trouble, field: &str) -> Failed {
        let line = Refused::new(Fault::NotJson, 1, "").lined(standing.text, &[&self.name, field]).line();
        Failed { trouble, line, field: format!("kinds.{}.{field}", self.name) }
    }

    /// The attribute of the fact named `name`, which the project declares.
    fn attribute(&self, standing: &Standing<'_>, name: &str, field: &str) -> Result<Uuid, Failed> {
        standing.names.resolve(name, standing.declared).map_err(|refused| self.failed(standing, Trouble::Definitions(refused.fault()), field))
    }

    /// The call as the unit takes it, pinned to the version deploy holds of its operation, every name turned to its attribute.
    fn call(&self, standing: &Standing<'_>, file: &CallFile) -> Result<Call, Failed> {
        let version = standing.pinned.get(&file.operation).copied().ok_or_else(|| self.failed(standing, Trouble::OperationNotPinned, "operation"))?;
        let target = self.attribute(standing, &file.target, "target")?;
        let mut sources: Vec<(&str, Uuid)> = Vec::with_capacity(file.sources.len());
        for source in &file.sources {
            sources.push((source.parameter.as_str(), self.attribute(standing, &source.fact, "sources")?));
        }
        Call::new(&file.operation, version, target, &file.stated, &sources).map_err(|refusal| self.failed(standing, Trouble::Kind(refusal), "calls"))
    }

    /// The origin as the unit takes it, each case made by its own door.
    fn origin_of(&self, standing: &Standing<'_>) -> Result<Origin, Failed> {
        let kind = |refusal: KindRefusal| self.failed(standing, Trouble::Kind(refusal), "origin");
        match &self.origin {
            OriginFile::Signed => Ok(Origin::Signed),
            OriginFile::Scheduled { follows, due, calls } => {
                let due = match due {
                    DueFile::Period { first, period } => Due::period(*first, *period).map_err(kind)?,
                    DueFile::Fact { name } => Due::fact(self.attribute(standing, name, "due")?),
                };
                Origin::scheduled(follows, due, self.call(standing, calls)?).map_err(kind)
            }
            OriginFile::Reacting { follows, calls } => Origin::reacting(follows, self.call(standing, calls)?).map_err(kind),
        }
    }

    /// The trigger kind the file's text makes: its origin and its facts, each made by the trigger unit's own door and the whole held to
    /// its `satisfiable`.
    ///
    /// # Errors
    /// `OperationNotPinned` for a call whose operation `standing` holds no version of; a definitions fault for a fact name the project
    /// does not declare; the kind unit's refusal of the name of a followed kind, a due time, a call, a repeated fact; each on the line
    /// and the field it names.
    pub fn make(&self, standing: Standing<'_>) -> Result<Made, Failed> {
        let mut body = Trigger::new(self.origin_of(&standing)?);
        let mut facts = Vec::with_capacity(self.facts.len());
        for fact in &self.facts {
            let attribute = self.attribute(&standing, &fact.name, "facts")?;
            let mark = if fact.sensitive { Sensitivity::Sensitive } else { Sensitivity::NotSensitive };
            body = body.with(attribute, mark).map_err(|refusal| self.failed(&standing, Trouble::Kind(refusal), "facts"))?;
            facts.push(fact.name.clone());
        }
        body.satisfiable().map_err(|refusal| self.failed(&standing, Trouble::Kind(refusal), "origin"))?;
        let mut bytes = Vec::new();
        body.put(&mut bytes);
        Ok(Made { body, bytes, facts })
    }
}
