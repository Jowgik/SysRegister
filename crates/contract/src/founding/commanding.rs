//! Makes the founding act of a wall.

use crate::founding::founder::Founder;
use crate::founding::placing::Placing;
use crate::refusal::Refusal;
use engine::command::{Command, Founding};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal as EngineRefusal;
use trigger::claim::Signer;

impl Founder {
    /// The founding act signed by `signer`, for `reason`: the first agent started under the Agent kind, each of `declarations`
    /// declared, and every operation the engine names granted to the first agent.
    ///
    /// # Errors
    /// The engine's refusal of the kind's carried facts or of the act.
    pub fn command(self, signer: Signer, reason: &str, declarations: &[FactDeclaration]) -> Result<Command, Refusal> {
        let carried = match self.placing {
            Placing::Itself => Carried::declared(self.wall, &self.kind, declarations),
            Placing::Under { project, declaring } => Carried::moved(project, &Self::agent_kind(project)?, *declaring, declarations),
        }
        .map_err(EngineRefusal::Carry)?;
        let mut founding = Founding::new(signer, String::from(reason), self.first, &carried)?;
        for declaration in declarations.iter().cloned() {
            founding = founding.declaring(declaration);
        }
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        Ok(Command::try_from(founding)?)
    }
}
