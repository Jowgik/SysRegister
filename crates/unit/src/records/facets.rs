//! What a record-like kind declares about its unit.

use crate::links::Links;
use crate::records::business_date::BusinessDate;
use crate::records::describes::Describes;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::{Over, Rules};
use crate::unique::Comparison;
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
    /// The facts it declares unique, each with the comparison two values of it are held equal by: two of its units never hold one
    /// value of an attribute here (founder, 2026-11-26: "fact is also kind property"; the uniqueness rule is the kind's, off
    /// unless it is declared). The comparison, and the folding table an ignoring-case one pins, is a field of the sealed kind
    /// version (founder-rulings.md, 2026-11-29, "B").
    pub(super) unique: BTreeMap<Uuid, Comparison>,
    /// The fact it marks as its business date, at most one (founder-rulings.md, 2026-11-29, "C1"). The as-of read takes it.
    pub(super) business_date: BusinessDate,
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
        Ok(Self { attributes: BTreeMap::from([(state, mark)]), state, steps: BTreeMap::from([(first.clone(), BTreeSet::new())]), first, unique: BTreeMap::new(), business_date: BusinessDate::Unmarked, rules: Rules::none(Over::Unit), links: Links::none() })
    }

    /// Whether the facts of `attribute` are unique among the kind's units.
    #[must_use]
    pub(super) fn is_unique(&self, attribute: Uuid) -> bool {
        self.unique.contains_key(&attribute)
    }

    /// The comparison the kind holds the fact of `attribute` by, when it declares it unique.
    #[must_use]
    pub(super) fn unique_comparison(&self, attribute: Uuid) -> Option<Comparison> {
        self.unique.get(&attribute).cloned()
    }

    /// The attributes the kind declares unique, in order.
    pub(super) fn unique_attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.unique.keys().copied()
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
