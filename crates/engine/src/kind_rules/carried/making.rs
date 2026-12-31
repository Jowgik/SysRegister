//! Makes a carried version through the declarations' doors.

use crate::cause::Cause;
use crate::declaration::fact::FactDeclaration;
use crate::declaration::refusal::Refusal as DeclarationRefusal;
use crate::kind_rules::carried::source::Source;
use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::declaring::Declaring;
use crate::kind_rules::kinds::{Held, HeldKind};
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::shelf::{Body, Version};

impl Carried {
    /// `version` as the project `project` declares it, with the fact declarations `declarations` that stand for the attributes it names.
    ///
    /// # Errors
    /// `VersionNotNext` for a version below 1, `BodyMalformed` for a body its class does not read; JG056 (`AttributeNotDeclared`) for
    /// the first attribute no declaration stands for.
    pub fn declared<'a, B: Body>(project: Uuid, version: &Version<B>, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        Self::of(Source::Declared, project, version, None, declarations)
    }

    /// The body of `earlier`, a version the project declared, as the project declares it again under the number `next`, with the sealed act
    /// that declared `earlier` (`declaring`) and the declarations that stand for its attributes: the declaration of a rollback.
    ///
    /// # Errors
    /// As `declared`.
    pub fn redeclared<'a>(project: Uuid, earlier: &Held, next: i64, declaring: Declaring, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        let held = Held::stored(earlier.class().number(), earlier.name(), next, &earlier.encoded()).map_err(Cause::Kind)?;
        Self::standing(Source::Redeclared(earlier.version()), project, Some(declaring), held, declarations)
    }

    /// `held`, a version the project declared to restore its version `restored`, as a wall moves to it, with the project's sealed act that
    /// declared `held` (`declaring`): the move of a rollback.
    ///
    /// # Errors
    /// As `moved`.
    pub fn moved_back<'a>(project: Uuid, held: Held, restored: i64, declaring: Declaring, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        Self::standing(Source::MovedBack(restored), project, Some(declaring), held, declarations)
    }

    /// `version`, as the project `project` declared it, as a wall moves to it, with the declarations that stand for its attributes and
    /// the project's act that declared it, sealed (`declaring`): the wall judges the move by it alone (`traced`).
    ///
    /// # Errors
    /// As `declared`.
    pub fn moved<'a, B: Body>(project: Uuid, version: &Version<B>, declaring: Declaring, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        Self::of(Source::Moved, project, version, Some(declaring), declarations)
    }

    /// `version`, as the wall `project` declared it as its own project, as that wall moves to it: the wall holds the version itself,
    /// so the move carries no declaring act of another wall (design.md 4.7: "each wall verifies alone"). The judge refuses it on any
    /// wall that is not its own project (`Carried::own`).
    ///
    /// # Errors
    /// As `declared`.
    pub fn moved_own<'a, B: Body>(project: Uuid, version: &Version<B>, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        Self::of(Source::MovedOwn, project, version, None, declarations)
    }

    /// A version the project `project` declares, given as a developer's body gives it: its class number, name, version and the bytes of its
    /// body, read by the class's own reading of a body (`HeldKind::stored`), with the fact declarations `declarations` that stand for the
    /// attributes it names. The same checks as `declared`, from what a stored kind holds.
    ///
    /// # Errors
    /// As `declared`; `ClassUnknown` for a class no body has.
    pub fn declared_stored<'a>(project: Uuid, class: i64, name: &str, version: i64, body: &[u8], declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        let held = Held::stored(class, name, version, body).map_err(Cause::Kind)?;
        Self::standing(Source::Declared, project, None, held, declarations)
    }

    fn of<'a, B: Body>(source: Source, project: Uuid, version: &Version<B>, declaring: Option<Declaring>, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        let held = Held::stored(version.class().number(), version.name(), version.version(), &version.encoded()).map_err(Cause::Kind)?;
        Self::standing(source, project, declaring, held, declarations)
    }

    /// The carried version made of a held kind whose attributes `declarations` stand for.
    fn standing<'a>(source: Source, project: Uuid, declaring: Option<Declaring>, held: Held, declarations: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Self, Cause> {
        Self::covered(&held, &[], declarations.into_iter().map(FactDeclaration::attribute))?;
        Ok(Self { source, declaring, project, held })
    }

    /// Whether every attribute `held` names is `declared` or is one of `own`, the attributes the carrying act declares itself; JG056
    /// for the first it names that neither stands for. The one check, so no value of the type is made past it.
    pub(super) fn covered(held: &Held, own: &[Uuid], declared: impl Iterator<Item = Uuid>) -> Result<(), Cause> {
        let standing: BTreeSet<Uuid> = declared.chain(own.iter().copied()).collect();
        if held.named_attributes().iter().all(|attribute| standing.contains(attribute)) { Ok(()) } else { Err(Cause::of_declaration(DeclarationRefusal::AttributeNotDeclared.into())) }
    }
}
