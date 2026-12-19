//! A unit a command starts.

use crate::command::fact_ask::FactAsk;
use base::id::{self, Uuid};
use node::link::Held;
use record::value::Sides;

/// A unit the transaction starts (rule 3): its id, its two sides (rule 4), the kind and the version of it the unit is realized
/// under, and the facts it states. A start has no line of value: its opening value is a path from a unit declared to owe. A start
/// takes its kind when it is made (`record::start::Under`), so a start of no kind does not compile (founder-rulings.md#atoms-and-units, 2026-11-17:
/// "every unit must have a kind"); the kind is a property of the unit, held once in its start row, not facts it states. The id is issued here, by
/// the engine, when the start is made (founder-rulings.md#atoms-and-units: "set once by the engine"): a caller reads it
/// with `unit` to name the unit in a path or a later command. The one constructor that takes an id is `of_version_as`, for the id another
/// engine of Jowgik's own issued on the platform wall (docs/design/proposal-control-plane.md, design item 4). A start is made from its kind version (`of_version`, `of_mod`) and holds the attribute the kind
/// states a unit's state by (design.md 4.8), so the act's ceilings count that fact with the start and not with the facts (design.md section 6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Starting {
    pub(super) unit: Uuid,
    pub(super) sides: Sides,
    pub(super) kind: record::start::Under,
    pub(super) state: Uuid,
    pub(super) facts: Vec<FactAsk>,
}

impl Held for Starting {
    fn member(&self) -> node::member::Member {
        node::member::Member::Record(self.unit)
    }
}

impl Starting {
    /// A start of a unit of the kind version `version` (an entity's or an agent's), which gives it its kind name, its version and its two sides: no sides are
    /// chosen and no kind is named by text, so a start whose sides differ from its kind's is no program (founder, 2026-11-20:
    /// "no runtime. all must be typed."). The unit's id is issued now.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold, which the shelf already refused when it declared the kind.
    pub fn of_version<B: unit::shelf::Startable>(version: &unit::shelf::Version<B>) -> Result<Self, record::refusal::Refusal> {
        Self::of_version_as(version, id::issue())
    }

    /// A start of a unit of the kind version `version` under the id `unit`, which the caller carries instead of the engine issuing one
    /// (a product's engine starts a developer, an organization and a product under the ids the platform wall issued). The id is the
    /// caller's to keep unique: a second start of the same unit is refused by the writer as any repeated start is.
    ///
    /// # Errors
    /// As `of_version`.
    pub fn of_version_as<B: unit::shelf::Startable>(version: &unit::shelf::Version<B>, unit: Uuid) -> Result<Self, record::refusal::Refusal> {
        let kind = record::start::Under::of(version.name(), version.version())?;
        Ok(Self { unit, sides: version.body().start_sides(), kind, state: version.body().state_attribute(), facts: Vec::new() })
    }

    /// A start of a unit that holds its own mod `made` of a version of an entity or an agent kind (design.md 4.7, 4.8): the mod gives
    /// the kind's name and version it modifies, its class and its body, and the unit's two sides and its state attribute are those of
    /// the mod's body, so no text is named and no sides are chosen. The unit's id is issued now.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name or a body a text column does not hold.
    pub fn of_mod<B: unit::shelf::Startable>(made: &unit::mods::Mod<B>) -> Result<Self, record::refusal::Refusal> {
        let modding = record::start::Modded::of(made.class().number(), &made.encoded())?;
        let kind = record::start::Under::modded(made.kind(), made.version(), modding)?;
        Ok(Self { unit: id::issue(), sides: made.body().start_sides(), kind, state: made.body().state_attribute(), facts: Vec::new() })
    }

    /// The id the engine issued to the unit this start begins.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The attribute the unit's state is stated by, as its kind version gave it.
    pub(crate) const fn state_attribute(&self) -> Uuid {
        self.state
    }

    /// The kind and version the unit is started under.
    pub(crate) const fn kind(&self) -> &record::start::Under {
        &self.kind
    }

    /// The unit's two sides.
    pub(crate) fn sides(&self) -> Sides {
        self.sides.clone()
    }

    /// The facts the start states, in the order asked.
    pub(crate) fn facts(&self) -> &[FactAsk] {
        &self.facts
    }
}
