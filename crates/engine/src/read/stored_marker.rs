//! Reads a unit's marked date from the stored acts.

use super::marker::marker;
use super::table::Read;
use crate::kind_rules::act_plan::modding;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::refusal::Rule;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use unit::records::BusinessDate;

impl Walls {
    /// The business date the kind version `under` names marks, as its declaring act carried it and the unit's own mod modifies it:
    /// the version is read from the wall's sealed action facts (`Carried::versions`), by name and version, never the version in force
    /// now and never an attribute a caller names.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` when no act of the wall carried that version; the refusals of `Carried::named` and of `modding`; the
    /// database's refusal and the refusal of a row whose tag fails.
    pub(super) async fn marker_of(&self, by: &Writer, under: &record::start::Under) -> Result<BusinessDate, Refusal> {
        let facts: Vec<action::fact::Row<'static, base::mark::Read>> = self.select(by, &Read::<action::fact::Row<'static, base::mark::Read>>::of()?).await?;
        let declared = Carried::named(by.wall(), &facts, under.name(), under.version())?.ok_or(Rule::UnitOfNoKindInForce)?;
        let held = modding(under, declared.held())?;
        Ok(marker(held.as_ref()))
    }
}
