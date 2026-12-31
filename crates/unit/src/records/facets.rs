//! What a record-like kind declares about its unit.

use crate::links::Links;
use crate::records::business_date::BusinessDate;
use crate::records::describes::Describes;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use crate::unique::{Comparison, UniqueKey};
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What a record-like kind declares about its unit: the attributes its facts may state, each marked, the attribute its state is
/// stated by, the state a unit starts in, the steps from state to state and the rules over its facts. A unit is in one state, the
/// value of its state attribute; a step not named is refused. The state attribute is among the attributes. Every state the kind
/// names is a key of `steps`, the first state from the start and each state a step reaches from that step on, so whether the kind
/// names a state, and whether a step leaves it, is one keyed read. Grown only by its own methods, each of which keeps that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facets {
    pub(super) attributes: BTreeMap<Uuid, Sensitivity>,
    pub(super) state: Uuid,
    pub(super) first: String,
    pub(super) steps: BTreeMap<String, BTreeSet<String>>,
    /// The unique keys it declares, in the order declared: none of its units holds one value of every fact of a key together
    /// (founder, 2026-11-26: "fact is also kind property"; the uniqueness rule is the kind's, off unless it is declared). A key of
    /// one fact is the single unique fact the kind declared before; the order of a key's facts is kept. The comparison of each part,
    /// and the folding table an ignoring-case one pins, is a field of the sealed kind version (founder-rulings.md, 2026-11-29,
    /// "B").
    pub(super) unique: Vec<UniqueKey>,
    /// The fact it marks as its business date, at most one (founder-rulings.md, 2026-11-29, "C1"). The as-of read takes it.
    pub(super) business_date: BusinessDate,
    /// The facts it marks fixed (write once): after a unit first asserts a fact of one, no later change or retract of it is
    /// allowed. Off until the kind or a unit's mod marks it; none unless declared.
    pub(super) fixed: BTreeSet<Uuid>,
    /// The states it marks final (settled): a final state has no outgoing step, and no later version of the kind may add one.
    /// None unless declared.
    pub(super) final_states: BTreeSet<String>,
    /// The rules over its facts it declares; none unless it declares some.
    pub(super) rules: Rules,
    /// The links an entity declares, none unless it declares some (founder-rulings.md#place, 2026-12-01). Held here so the entity's
    /// parts stay the three its makers judge together; only the entity writes and reads them, as the last part of its body.
    pub(super) links: Links,
}

impl Facets {
    /// The facets of a kind whose state is stated by `state`, marked `mark`, and starts as `first`, with no other fact, no step
    /// and no rule yet.
    pub(crate) fn new(state: Uuid, first: &str, mark: Sensitivity) -> Result<Self, Refusal> {
        let first = base::text::named(first)?;
        Ok(Self { attributes: BTreeMap::from([(state, mark)]), state, steps: BTreeMap::from([(first.clone(), BTreeSet::new())]), first, unique: Vec::new(), fixed: BTreeSet::new(), final_states: BTreeSet::new(), business_date: BusinessDate::Unmarked, rules: Rules::none(Over::Unit), links: Links::none() })
    }

    /// The unique keys the kind declares, in the order declared.
    #[must_use]
    pub(super) fn unique_keys(&self) -> &[UniqueKey] {
        &self.unique
    }

    /// Whether `attribute` is one fact of any unique key of the kind.
    #[must_use]
    pub(super) fn is_unique(&self, attribute: Uuid) -> bool {
        self.unique.iter().any(|key| key.contains(attribute))
    }

    /// The comparison the kind holds the fact of `attribute` by in its first unique key that names it.
    #[must_use]
    pub(super) fn unique_comparison(&self, attribute: Uuid) -> Option<Comparison> {
        for key in &self.unique {
            if let Some(comparison) = key.comparison(attribute) {
                return Some(comparison.clone());
            }
        }
        None
    }

    /// The attributes the kind declares unique, each once, in the order declared.
    pub(super) fn unique_attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        let mut seen: BTreeSet<Uuid> = BTreeSet::new();
        let mut ordered: Vec<Uuid> = Vec::new();
        for key in &self.unique {
            for attribute in key.attributes() {
                if seen.insert(attribute) {
                    ordered.push(attribute);
                }
            }
        }
        ordered.into_iter()
    }

    /// The facts the kind marks fixed (write once), in the order of their ids.
    pub(super) fn fixed_attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.fixed.iter().copied()
    }

    /// Whether the fact of `attribute` is marked fixed (write once).
    #[must_use]
    pub(super) fn is_fixed(&self, attribute: Uuid) -> bool {
        self.fixed.contains(&attribute)
    }

    /// The states the kind marks final (settled), in the order of their names.
    pub(super) fn final_states(&self) -> impl Iterator<Item = &str> + '_ {
        self.final_states.iter().map(String::as_str)
    }

    /// Whether the state `state` is marked final (settled).
    #[must_use]
    pub(super) fn is_final(&self, state: &str) -> bool {
        self.final_states.contains(state)
    }

    /// Whether the kind names a step that leaves `state`.
    #[must_use]
    pub(super) fn has_outgoing(&self, state: &str) -> bool {
        self.steps.get(state).is_some_and(|reached| !reached.is_empty())
    }

    /// The fact the kind marks as its business date.
    #[must_use]
    pub fn business_date(&self) -> BusinessDate {
        self.business_date.clone()
    }

    /// The rules declared.
    #[must_use]
    pub const fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The steps, each as the state it leaves and the state it reaches, in order.
    pub fn steps(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.steps.iter().flat_map(|(from, reached)| reached.iter().map(move |to| (from.as_str(), to.as_str())))
    }

    /// The attribute the state is stated by.
    #[must_use]
    pub const fn state(&self) -> Uuid {
        self.state
    }

    /// The state a unit starts in.
    #[must_use]
    pub fn first(&self) -> &str {
        &self.first
    }

    /// Whether the kind names the state `state`: the state a unit starts in, or one a step leaves or reaches.
    #[must_use]
    pub fn names_state(&self, state: &str) -> bool {
        self.steps.contains_key(state)
    }

    /// Whether a step of the kind goes from `from` to `to`.
    pub(super) fn steps_to(&self, from: &str, to: &str) -> bool {
        self.steps.get(from).is_some_and(|reached| reached.contains(to))
    }
}

impl Describes for Facets {
    fn described(&self) -> &BTreeMap<Uuid, Sensitivity> {
        &self.attributes
    }
}
