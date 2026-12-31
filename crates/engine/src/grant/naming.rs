//! What a caller names when it calls an operation kind.

use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::{Arguments, Item, Source};

/// One item of a call with each personal fact value mapped, in the item's own order.
fn mapped_item<F>(item: &Item, list: Option<&str>, personal: &crate::grant::personal::Personal<'_>, f: &mut F) -> Result<Item, crate::refusal::Refusal>
where
    F: FnMut(Source<'_>, Option<Uuid>, &FactValue) -> Result<FactValue, crate::refusal::Refusal>,
{
    let mut facts: Vec<(String, FactValue)> = Vec::with_capacity(item.facts().len());
    for (name, value) in item.facts() {
        let source = match list {
            Some(list) => Source::Field { list, field: name.as_str() },
            None => Source::Argument(name.as_str()),
        };
        let value = if personal.holds(&source) {
            let owner = personal.owner(&source);
            f(source, owner, value)?
        } else {
            value.clone()
        };
        facts.push((name.clone(), value));
    }
    let facts_ref: Vec<(&str, FactValue)> = facts.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    let units_ref: Vec<(&str, Uuid)> = item.units().iter().map(|(name, unit)| (name.as_str(), *unit)).collect();
    Ok(Item::of(&facts_ref, &units_ref))
}

/// The arguments of a call with each personal fact value mapped, in the argument order the stored form writes.
fn mapped_arguments<F>(arguments: &Arguments, personal: &crate::grant::personal::Personal<'_>, f: &mut F) -> Result<Arguments, crate::refusal::Refusal>
where
    F: FnMut(Source<'_>, Option<Uuid>, &FactValue) -> Result<FactValue, crate::refusal::Refusal>,
{
    let mut own: Vec<(String, FactValue)> = Vec::with_capacity(arguments.facts().len());
    for (name, value) in arguments.facts() {
        let source = Source::Argument(name.as_str());
        let value = if personal.holds(&source) {
            let owner = personal.owner(&source);
            f(source, owner, value)?
        } else {
            value.clone()
        };
        own.push((name.clone(), value));
    }
    let own_ref: Vec<(&str, FactValue)> = own.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    let units_ref: Vec<(&str, Uuid)> = arguments.units().iter().map(|(name, unit)| (name.as_str(), *unit)).collect();
    let mut out = Arguments::of(&own_ref, &units_ref);
    for (list, items) in arguments.lists() {
        let mut mapped = Vec::with_capacity(items.len());
        for item in items {
            mapped.push(mapped_item(item, Some(list.as_str()), personal, f)?);
        }
        out = out.listing(list, mapped);
    }
    Ok(out)
}

/// What a caller names when it calls a developer's operation kind (docs/design.md 4.2: the wall writer expands the operation "from
/// the declaration version it holds"): the kind's name, the version it calls, the grant its trigger is signed under and its
/// arguments. It names no kind body: the writer reads the kind from the kinds its wall holds (`Naming::resolve`) and the grant
/// claimed here must be the held kind's, or the trigger's action is refused (`ActionNotOperation`). Made only by `Naming::of`
/// and `Naming::giving`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    pub(super) kind: unit::Pinned,
    pub(super) grant: Operation,
    pub(super) arguments: Arguments,
}

impl Naming {
    /// The call of the kind `kind`, its trigger signed under `grant`, with `arguments`.
    #[must_use]
    pub fn of(kind: unit::Pinned, grant: Operation, arguments: &[(&str, FactValue)]) -> Self {
        Self { kind, grant, arguments: Arguments::of(arguments, &[]) }
    }

    /// The kind's name and the version called.
    pub(crate) fn kind(&self) -> (&str, i64) {
        (self.kind.name(), self.kind.version())
    }

    /// Every part of the call but its units and lists (`handed`, `lists`), each named with no rest pattern: the kind's name, the
    /// version, the grant claimed and the arguments, so a part added to a call does not compile until the stored form of a command
    /// (`command::bytes`) writes it.
    pub(crate) fn parts(&self) -> (&str, i64, Operation, &[(String, FactValue)]) {
        let Self { kind, grant, arguments } = self;
        (kind.name(), kind.version(), grant.clone(), arguments.facts())
    }

    /// The existing units the call hands in, each the id of the unit its parameter names: stored with the call (`command::bytes`).
    #[must_use]
    pub fn handed(&self) -> &[(String, Uuid)] {
        self.arguments.units()
    }

    /// The items the call gives for each list parameter: stored with the call (`command::bytes`).
    #[must_use]
    pub fn lists(&self) -> &[(String, Vec<Item>)] {
        self.arguments.lists()
    }

    /// The grant the caller's trigger is signed under.
    pub(crate) fn claimed(&self) -> Operation {
        self.grant.clone()
    }

    /// The call with each personal fact value mapped by `f`, in the order the stored form writes its arguments and list items. A
    /// source the kind does not mark personal keeps its value; `f` receives the owner attribute a held kind binds the source to, or
    /// none for a kind the wall does not hold.
    ///
    /// # Errors
    /// `f`'s refusal of a personal value it cannot map.
    pub(crate) fn opened<F>(&self, kinds: &crate::kind_rules::kinds::WallKinds, sensitive: &std::collections::BTreeSet<Uuid>, mut f: F) -> Result<Self, crate::refusal::Refusal>
    where
        F: FnMut(Source<'_>, Option<Uuid>, &FactValue) -> Result<FactValue, crate::refusal::Refusal>,
    {
        let personal = self.personal(kinds, sensitive);
        let arguments = mapped_arguments(&self.arguments, &personal, &mut f)?;
        Ok(Self { kind: self.kind.clone(), grant: self.grant.clone(), arguments })
    }
}
