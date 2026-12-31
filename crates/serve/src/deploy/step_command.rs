//! A step as the act the developer signs.

use super::act::Act;
use super::step::StepAnswer;
use base::id;
use contract::definitions::Compiled;
use contract::refusal::Refusal;
use contract::wire;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::ending::{EndStep, KindEnd};
use engine::refusal::Refusal as EngineRefusal;
use trigger::claim::Signer;
use unit::shelf::Stored;

impl StepAnswer {
    /// The act of this step signed by `signer`, which names the step's wall: a declaring act of the attributes the step names, which
    /// `compiled` (the same file's compile) holds the declarations of, or a command that states the step's facts as its action's.
    ///
    /// # Errors
    /// `StepUnknown` for an attribute the file does not declare or an act no step has; the engine's or the abstract unit's refusal of
    /// the command, an id or a value.
    pub fn command(&self, signer: Signer, compiled: &Compiled) -> Result<Command, Refusal> {
        match self.act()? {
            Act::DeclareFacts => {
                let mut declaring = DeclaringCommand::new(signer, self.reason.clone())?;
                for attribute in &self.attributes {
                    let wanted = id::parse(attribute)?;
                    // The ids a step declares are the file's facts' and its measures' (`transaction_def`): the two derivations never meet.
                    declaring = match (compiled.declaration_of(wanted), compiled.name_of(wanted)) {
                        (Some(declaration), Some(name)) => declaring.declaring(Declare::Fact(declaration.clone().named(name)?)),
                        (None, None) if compiled.measures().iter().any(|(measure, _name)| *measure == wanted) => declaring.declaring(Declare::Measure(wanted)),
                        (Some(_) | None, None) | (None, Some(_)) => return Err(Refusal::StepUnknown),
                    };
                }
                Ok(Command::from(declaring))
            }
            Act::DeclareKind => {
                let carried = Carried::declared_stored(id::parse(&self.project)?, self.class, &self.kind, self.version, &wire::bytes(&self.body)?, compiled.declarations()).map_err(EngineRefusal::Carry)?;
                Self::stating(Command::new(signer, self.reason.clone(), Vec::new())?, &carried)
            }
            Act::Move => {
                let (project, body) = (id::parse(&self.project)?, wire::bytes(&self.body)?);
                let declaring = Declaring::decode(&wire::bytes(&self.declaring)?).map_err(|rule| Refusal::from(EngineRefusal::from(rule)))?;
                let carried = match Stored::of(self.class, &self.kind, self.version, &body)? {
                    Stored::Entity(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                    Stored::Agent(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                    Stored::Transaction(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                    Stored::Operation(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                    Stored::Membership(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                    Stored::Trigger(version) => Carried::moved(project, &version, declaring, compiled.declarations()),
                };
                Self::stating(Command::new(signer, self.reason.clone(), Vec::new())?, &carried.map_err(EngineRefusal::Carry)?)
            }
            Act::Deprecate => self.ends(signer, EndStep::Deprecated),
            Act::Keep => self.ends(signer, EndStep::Kept),
        }
    }

    /// The command `command` with the facts of `carried` stated as its action's.
    fn stating(mut command: Command, carried: &Carried) -> Result<Command, Refusal> {
        for fact in carried.facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }

    /// The command that takes the step `step` of the end of this step's kind.
    fn ends(&self, signer: Signer, step: EndStep) -> Result<Command, Refusal> {
        let mut command = Command::new(signer, self.reason.clone(), Vec::new())?;
        for fact in KindEnd::of(&self.kind, step).facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }
}
