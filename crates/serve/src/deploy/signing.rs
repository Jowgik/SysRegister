//! The signing of every act an answer's steps ask for.

use super::answer::DeployAnswer;
use base::id::Uuid;
use contract::definitions::Compiled;
use contract::refusal::Refusal;
use engine::command::Command;
use trigger::claim::Signer;

impl DeployAnswer {
    /// Every act the answer's steps ask for, signed, each with the wall it is for: `signer` gives the signer of one wall, and `compiled`
    /// is the compile of the file the deploy was asked of. The one place a step becomes an act, for `jowgik deploy` and for a test alike.
    ///
    /// # Errors
    /// A step's refusals (`StepUnknown`, the engine's or the abstract unit's); the signer's.
    pub fn signed(&self, compiled: &Compiled, signer: impl Fn(Uuid) -> Result<Signer, Refusal>) -> Result<Vec<(Uuid, Command)>, Refusal> {
        let mut acts = Vec::with_capacity(self.next.len());
        for step in &self.next {
            let wall = step.wall()?;
            acts.push((wall, step.command(signer(wall)?, compiled)?));
        }
        Ok(acts)
    }
}
