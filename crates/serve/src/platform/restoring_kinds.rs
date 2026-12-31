//! The version a rollback moves a wall's kind to, declared in the project when it does not hold it yet.

use crate::keeper::Keeper;
use crate::{Front, Opened};
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal as EngineRefusal;

/// One kind of one wall a rollback moves: the version it moves to and the earlier version that one restores.
#[derive(Debug)]
pub struct RolledBack {
    pub(super) wall: Uuid,
    pub(super) kind: String,
    pub(super) version: i64,
    pub(super) restored: i64,
}

impl Front {
    /// The version the wall `wall`, which holds the version `current` of the kind `kind`, is rolled back to (design.md 4.7: "a rollback
    /// declares the earlier version's body as the next version and moves the walls to it"): the project's next version, holding the body of
    /// the one before `current`, declared by `keeper` for `reason`. An earlier version a rollback declared stands for the one it restores, so
    /// the version named is always the one that first declared the body. None when no version is before `current`, or when a rollback made
    /// `current`: the wall is rolled back already, so an order sent again moves nothing further. A version above `current` that restores the
    /// same one, declared for another wall or by an order that stopped, is taken and none is declared anew.
    ///
    /// # Errors
    /// `ProductKeysUnheld` for a keeper with no seat on the project's wall; `HeadUnknown` while the sealer has not signed the act that
    /// declared the version restored; the refusals of the reads and of the declaring act.
    pub(super) async fn rolled_back(&self, project: &Opened, keeper: &Keeper, reason: &str, held: (Uuid, &str, i64)) -> Result<Option<RolledBack>, Refusal> {
        let (wall, kind, current) = held;
        let carriages = self.carriages(project).await?;
        if carriages.restored_by(kind, current).is_some() {
            return Ok(None);
        }
        let versions = carriages.versions_of(kind)?;
        let Some(earlier) = versions.iter().rev().map(|(declaration, _transaction, _act)| declaration.version()).find(|version| *version < current) else {
            return Ok(None);
        };
        let restored = match carriages.restored_by(kind, earlier) {
            Some(first) => first,
            None => earlier,
        };
        let taken = versions.iter().rev().map(|(declaration, _transaction, _act)| declaration.version()).find(|version| *version > current && carriages.restored_by(kind, *version) == Some(restored));
        if let Some(version) = taken {
            return Ok(Some(RolledBack { wall, kind: String::from(kind), version, restored }));
        }
        let (first, transaction, _act) = versions.iter().find(|(declaration, _transaction, _act)| declaration.version() == restored).ok_or(Refusal::KindUnknown)?;
        let next = record::version::next_after(versions.last().map(|(declaration, _transaction, _act)| declaration.version()))?;
        let declaring = self.walls(&project.environment).declaring(&project.writer, *transaction).await?;
        let declarations: Vec<FactDeclaration> = self.standing(project).await?.into_values().collect();
        let carried = Carried::redeclared(project.writer.wall(), first.held(), next, declaring, declarations.iter()).map_err(EngineRefusal::Carry)?;
        let seat = self.seat(project, keeper).await?.ok_or(Refusal::ProductKeysUnheld)?;
        let _declared = Refusal::applied(&project.writer.apply(keeper.carries(&seat, reason, &carried)?).await?)?;
        Ok(Some(RolledBack { wall, kind: String::from(kind), version: next, restored }))
    }

    /// The move of a rollback, `rolled`, as its wall's act carries it, with the project's sealed act that declared the version.
    ///
    /// # Errors
    /// `HeadUnknown` while the sealer has not signed that act; `KindUnknown` for a version the project does not hold; the refusals of the
    /// reads.
    pub(super) async fn moving_back(&self, project: &Opened, rolled: &RolledBack) -> Result<Carried, Refusal> {
        let carriages = self.carriages(project).await?;
        let versions = carriages.versions_of(&rolled.kind)?;
        let (declaration, transaction, _act) = versions.iter().find(|(declaration, _transaction, _act)| declaration.version() == rolled.version).ok_or(Refusal::KindUnknown)?;
        let declaring = self.walls(&project.environment).declaring(&project.writer, *transaction).await?;
        let declarations: Vec<FactDeclaration> = self.standing(project).await?.into_values().collect();
        Ok(Carried::moved_back(project.writer.wall(), declaration.held().clone(), rolled.restored, declaring, declarations.iter()).map_err(EngineRefusal::Carry)?)
    }
}
