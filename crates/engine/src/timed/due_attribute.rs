//! Whether the attribute a kind is due by is declared a time.

use crate::cause::Cause;
use crate::declaration::Terms;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use base::fact::FactType;
use base::id::Uuid;
use unit::triggers::{Due, Origin, Trigger};

/// Whether the due time of the trigger kind `body` is a time: a scheduled kind due at the time its units state names an attribute
/// whose standing declaration is of a time; every other origin holds. `terms` gives the declarations that stand for an attribute, as
/// the wall holds them when the act is decided. The one check, for a version a wall moves to (`Timed::moved_under`'s caller, the
/// writer).
///
/// # Errors
/// The refusal of `terms`; `AttributeNotDeclared` for an attribute no declaration stands for; `DueAttributeNotTime` for one whose
/// standing declaration is of another type.
pub(crate) fn due_holds(body: &Trigger, terms: impl FnOnce(Uuid) -> Result<Terms, Cause>) -> Result<(), Cause> {
    match body.origin() {
        Origin::Scheduled { due: Due::Fact { attribute }, .. } => {
            match terms(*attribute)?.fact_type_of(*attribute).map_err(Cause::of_declaration)? {
                FactType::Time => Ok(()),
                FactType::Amount | FactType::YesNo | FactType::Text | FactType::Bytes | FactType::Number | FactType::Decimal => {
                    Err(Cause::Kind(KindRule::Firing(Refusal::DueAttributeNotTime)))
                }
            }
        }
        Origin::Scheduled { due: Due::Period { .. }, .. } | Origin::Reacting { .. } | Origin::Signed => Ok(()),
    }
}

impl Timed {
    /// Whether these kinds admit `declaration`, a fact declaration an act makes: a declaration of an attribute a scheduled kind in force
    /// is due by (`due_by`, one keyed read) must be of a time, as the wall's move to the kind was held to (`due_holds`), so
    /// no value of another type stands where a due time is read.
    ///
    /// # Errors
    /// `DueAttributeNotTime` for a declaration of another type of an attribute a kind in force is due by.
    pub(crate) fn admits(&self, declaration: &crate::declaration::fact::FactDeclaration) -> Result<(), KindRule> {
        if !self.due_by.contains_key(&declaration.attribute()) {
            return Ok(());
        }
        match declaration.limits().fact_type() {
            FactType::Time => Ok(()),
            FactType::Amount | FactType::YesNo | FactType::Text | FactType::Bytes | FactType::Number | FactType::Decimal => {
                Err(KindRule::Firing(Refusal::DueAttributeNotTime))
            }
        }
    }
}
