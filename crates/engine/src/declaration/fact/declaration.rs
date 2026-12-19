//! An attribute declared with its fact type and limits.

use super::limits::Limits;
use super::stated::StatedLimits;
use crate::declaration::refusal::FactRefusal as Refusal;
use base::fact::Need;
use base::id::Uuid;
use base::text;

/// An attribute declared with its fact type and limits: made only by `parse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactDeclaration {
    pub(super) attribute: Uuid,
    pub(super) limits: Limits,
    pub(super) required: Need,
    /// The name the declaring act states for the fact, held by the stored command alone: no row of a table holds it, so a declaration
    /// read from its row has none (`named`).
    pub(super) name: Option<String>,
}

impl FactDeclaration {
    /// Outside text naming the attribute, and the stated type and limits.
    ///
    /// # Errors
    /// The abstract unit's refusal when the text is no id of version 7; `FactTypeUnknown`, `LimitsMissing`,
    /// `LimitsReversed`, `LimitOutOfType`, `LimitNotOfType`, `ChoiceOutsideLimits` or `ChoiceRepeated` when the limits are
    /// not the limits of the type.
    pub fn parse(attribute: &str, stated: &StatedLimits) -> Result<Self, Refusal> {
        Self::of(base::id::parse(attribute)?, stated)
    }

    /// The declaration of `attribute`, an id already held as one (a stored command's bytes, a constant of the caller's), with the
    /// limits `stated`: the id is held to the one check of an id (`base::id::from_bytes`) as a parsed one is.
    ///
    /// # Errors
    /// The abstract unit's refusal when the id is not of version 7; the refusals of `parse` for the limits.
    pub fn of(attribute: Uuid, stated: &StatedLimits) -> Result<Self, Refusal> {
        Ok(Self { attribute: base::id::from_bytes(*attribute.as_bytes())?, limits: Limits::parse(stated)?, required: stated.required.clone(), name: None })
    }

    /// The declaration stated with the name `name`, the word its developer calls the fact by: the declaring act carries it beside the
    /// declaration (a stored command writes it under its own case), so it is sealed and audited with the act. The declaration is as it
    /// was in every other part; the declarations' rows hold no name, so one declared before names were stated has none.
    ///
    /// # Errors
    /// The abstract unit's `TextHoldsNul` or `TextTooLong`.
    pub fn named(mut self, name: &str) -> Result<Self, base::refusal::Refusal> {
        self.name = Some(text::named(name)?);
        Ok(self)
    }

    /// The name the declaring act stated for the fact, none when it stated none.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The attribute.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// Whether a start must state a fact of the attribute (JG314), as the typed case.
    #[must_use]
    pub fn need(&self) -> Need {
        self.required.clone()
    }

    /// The limits, and through them the fact type.
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
    }
}
