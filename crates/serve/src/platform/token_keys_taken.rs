//! The platform wall's taking of the TokenKey kind when it was founded before it.

use super::declarations::{declarations, token_declarations};
use super::wall::Platform;
use crate::Opened;
use crate::deploy::standing_of;
use contract::refusal::Refusal;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::HeldKind;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;

/// The reason of the operator's move to the TokenKey kind.
pub(super) const TOKEN_KEYS: &str = "moves to the TokenKey kind";

impl Platform {
    /// The platform wall `opened` holding the TokenKey kind: a wall founded before it declares the attributes the kind names that it does
    /// not hold, in one act, and moves to the kind in the next (design.md 4.7: each version comes in by the wall's own move act). A start
    /// that stopped between the two is finished by the next one; a wall that holds the kind is left as it is.
    ///
    /// # Errors
    /// `KindUnknown` when the wall holds another version of the kind than this front knows; the refusals of the reads and of each act.
    pub(super) async fn token_keys_taken(&self, live: &Walls, opened: &Opened) -> Result<(), Refusal> {
        let wall = opened.writer.wall();
        let kind = &self.kinds.token_key;
        let held = crate::reading::carriages_of(live, opened).await?.in_force(wall)?;
        match held.in_force(kind.name()).map(HeldKind::version) {
            Some(version) if version == kind.version() => return Ok(()),
            Some(_another) => return Err(Refusal::KindUnknown),
            None => {}
        }
        let standing = standing_of(live, opened).await?;
        let missing: Vec<_> = token_declarations()?.into_iter().filter(|declared| !standing.contains_key(&declared.attribute())).collect();
        if !missing.is_empty() {
            let mut declaring = DeclaringCommand::new(self.signer()?, String::from("declares what a token key states"))?;
            for declared in missing {
                declaring = declaring.declaring(Declare::Fact(declared));
            }
            let _declared = Refusal::applied(&opened.writer.apply(Command::from(declaring)).await?)?;
        }
        let carried = Carried::moved_own(wall, kind, &declarations()?).map_err(EngineRefusal::Carry)?;
        let _moved = Refusal::applied(&opened.writer.apply(self.moving(TOKEN_KEYS, &carried)?).await?)?;
        Ok(())
    }
}
