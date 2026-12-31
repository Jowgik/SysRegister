//! The door every record-like kind offers its facets through.

use crate::records::business_date::BusinessDate;
use crate::records::sealed;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::Rules;
use crate::unique::{Comparison, UniqueDeclaration, UniqueKey};
use base::fact::FactValue;
use base::id::Uuid;
use operators::rule::{Context, Rule};
use std::collections::BTreeMap;

/// A record-like kind (Entity, Agent): what it declares about its unit, read and grown through its `Facets`, the one owner of the
/// state machine. Sealed: only this crate's record-like kinds are `Stateful`.
pub trait Stateful: sealed::Faceted + Sized {
    /// The kind with a step from the state `from` to the state `to`; `from` is the first state or a state an earlier step
    /// reached.
    ///
    /// # Errors
    /// `StateUnknown` for a `from` the kind does not name yet, `StepRepeated` for a step named twice, or the abstract unit's
    /// refusal of the name `to`.
    fn then(mut self, from: &str, to: &str) -> Result<Self, Refusal> {
        self.facets_mut().then(from, to)?;
        Ok(self)
    }

    /// The kind with a fact of `attribute` among its facts, marked `mark`: every fact is declared sensitive or not.
    ///
    /// # Errors
    /// `AttributeRepeated` when the kind describes it already.
    fn with(mut self, attribute: Uuid, mark: Sensitivity) -> Result<Self, Refusal> {
        self.facets_mut().with(attribute, mark)?;
        Ok(self)
    }

    /// The kind with the fact of `attribute`, or the ordered list of facts, unique: no two of its units hold one value of the
    /// fact or of every fact in the list together (founder, 2026-11-26: "fact is also kind property"). The declaration is off
    /// until the developer sets it; the writer enforces it over the kind's units in the wall.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for an empty list; `AttributeRepeated` when one attribute is named twice in one key; `AttributeNotInKind`
    /// when the kind does not describe one attribute.
    fn unique<A: UniqueDeclaration>(mut self, attributes: A) -> Result<Self, Refusal> {
        self.facets_mut().unique_key(attributes.unique_key()?)?;
        Ok(self)
    }

    /// The kind with the fact of `attribute`, or the ordered list of facts, unique, each compared by `comparison`: exact, or
    /// ignoring case with the table it pins (design.md 4.3; founder-rulings.md, 2026-11-29, "B"). The declaration is off until
    /// the developer sets it.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for an empty list; `AttributeRepeated` when one attribute is named twice in one key; `AttributeNotInKind`
    /// when the kind does not describe one attribute.
    fn unique_by<A: UniqueDeclaration>(mut self, attributes: A, comparison: Comparison) -> Result<Self, Refusal> {
        self.facets_mut().unique_key(attributes.unique_key()?.compared(&comparison))?;
        Ok(self)
    }

    /// The kind with the ordered list of facts of `key` unique together: no two of its units hold one value of every fact of the
    /// key in its order. Same as `unique` with a key already made.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for an empty list; `AttributeRepeated` when one attribute is named twice in one key; `AttributeNotInKind`
    /// when the kind does not describe one attribute.
    fn unique_key<K: UniqueDeclaration>(mut self, key: K) -> Result<Self, Refusal> {
        self.facets_mut().unique_key(key.unique_key()?)?;
        Ok(self)
    }

    /// The kind with the ordered list of facts of `key` unique together, each compared by `comparison`.
    ///
    /// # Errors
    /// As `unique_key`.
    fn unique_key_by<K: UniqueDeclaration>(mut self, key: K, comparison: Comparison) -> Result<Self, Refusal> {
        self.facets_mut().unique_key(key.unique_key()?.compared(&comparison))?;
        Ok(self)
    }

    /// The unique keys the kind declares, in the order declared.
    fn unique_keys(&self) -> &[UniqueKey] {
        self.facets().unique_keys()
    }

    /// Whether the fact of `attribute` is unique among the kind's units.
    fn is_unique(&self, attribute: Uuid) -> bool {
        self.facets().is_unique(attribute)
    }

    /// The comparison the kind holds the fact of `attribute` by, when it declares it unique.
    fn unique_comparison(&self, attribute: Uuid) -> Option<Comparison> {
        self.facets().unique_comparison(attribute)
    }

    /// The attributes the kind declares unique, each once, in the order declared.
    fn unique_attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.facets().unique_attributes()
    }

    /// The kind with the fact of `attribute` marked fixed (write once): after a unit first asserts it, no later change or
    /// retract of it is allowed. The mark is off until declared.
    ///
    /// # Errors
    /// `AttributeNotInKind` when the kind does not describe `attribute`.
    fn fixed(mut self, attribute: Uuid) -> Result<Self, Refusal> {
        self.facets_mut().fixed(attribute)?;
        Ok(self)
    }

    /// Whether the fact of `attribute` is marked fixed (write once).
    fn is_fixed(&self, attribute: Uuid) -> bool {
        self.facets().is_fixed(attribute)
    }

    /// The facts the kind marks fixed (write once), in the order of their ids.
    fn fixed_attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.facets().fixed_attributes()
    }

    /// The kind with the state `state` marked final (settled): it has no outgoing step, and no later version of the kind may add
    /// one.
    ///
    /// # Errors
    /// `StateUnknown` when the kind does not name the state; `FinalStateReopened` when the state has an outgoing step.
    fn settled(mut self, state: &str) -> Result<Self, Refusal> {
        self.facets_mut().settled(state)?;
        Ok(self)
    }

    /// Whether the state `state` is marked final (settled).
    fn is_final(&self, state: &str) -> bool {
        self.facets().is_final(state)
    }

    /// The states the kind marks final (settled), in the order of their names.
    fn final_states(&self) -> impl Iterator<Item = &str> + '_ {
        self.facets().final_states()
    }

    /// The kind with `attribute`, a fact it describes, marked as its business date (founder-rulings.md, 2026-11-29, "C1").
    ///
    /// # Errors
    /// `AttributeNotInKind` when the kind does not describe `attribute`; `BusinessDateRepeated` when it marks one already.
    fn mark_business_date(mut self, attribute: Uuid) -> Result<Self, Refusal> {
        self.facets_mut().mark_business_date(attribute)?;
        Ok(self)
    }

    /// The fact the kind marks as its business date.
    fn business_date(&self) -> BusinessDate {
        self.facets().business_date()
    }

    /// The kind with `rule` among the rules its facts keep (founder, 2026-11-17: "we define set of generic operations allowed.
    /// the kinds and values will be only compared."). A rule is data over the generic operators of the operators crate; a fact
    /// of the unit it reads is one the kind describes; a fact of a member is a member kind's, not checked here.
    ///
    /// # Errors
    /// `AttributeNotInKind` for a fact of the unit the kind does not describe, `RuleRepeated` for a rule declared twice.
    fn ruled(mut self, rule: Rule) -> Result<Self, Refusal> {
        self.facets_mut().ruled(rule)?;
        Ok(self)
    }

    /// The rules the kind declares, in the order declared.
    fn rules(&self) -> &Rules {
        self.facets().rules()
    }

    /// Every rule the kind declares holds for what `context` reads: the unit's facts as they would stand after the act, a
    /// member's and the act's time. Judged when a unit is started or changed.
    ///
    /// # Errors
    /// `Operator` of the first rule, in the order declared, that does not hold or cannot be read.
    fn judged(&self, context: &Context<'_>) -> Result<(), Refusal> {
        self.facets().judged(context)
    }

    /// The steps the kind names, each as the state it leaves and the state it reaches, in order.
    fn steps(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.facets().steps()
    }

    /// The attribute the state is stated by.
    fn state(&self) -> Uuid {
        self.facets().state()
    }

    /// The state a unit starts in.
    fn first(&self) -> &str {
        self.facets().first()
    }

    /// Whether the kind names the state `state`: the state a unit starts in, or one a step leaves or reaches.
    fn names_state(&self, state: &str) -> bool {
        self.facets().names_state(state)
    }

    /// A unit moves from the state `from` to the state `to`: a step the kind names.
    ///
    /// # Errors
    /// `TransitionRefused`.
    fn moves(&self, from: &str, to: &str) -> Result<(), Refusal> {
        self.facets().moves(from, to)
    }

    /// The facts a unit starts with are the kind's: each attribute is one the kind describes, and the state fact is the first
    /// state.
    ///
    /// # Errors
    /// `AttributeNotInKind`, `StateMissing` or `StartStateWrong`.
    fn begins(&self, facts: &BTreeMap<Uuid, FactValue>) -> Result<(), Refusal> {
        self.facets().begins(facts)
    }

    /// The facts a unit stands with after a change are the kind's: each attribute is one the kind describes, and the state fact is
    /// still stated.
    ///
    /// # Errors
    /// `AttributeNotInKind` or `StateMissing`.
    fn stays(&self, facts: &BTreeMap<Uuid, FactValue>) -> Result<(), Refusal> {
        self.facets().stays(facts)
    }
}
