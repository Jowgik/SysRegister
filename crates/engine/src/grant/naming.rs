//! What a caller names when it calls an operation kind.

use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;

/// What a caller names when it calls a developer's operation kind (docs/design.md 4.2: the wall writer expands the operation "from
/// the declaration version it holds"): the kind's name, the version it calls, the grant its trigger is signed under and its
/// arguments. It names no kind body: the writer reads the kind from the kinds its wall holds (`Naming::resolve`) and the grant
/// claimed here must be the held kind's, or the trigger's action is refused (`ActionNotOperation`). Made only by `Naming::of`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    pub(super) kind: unit::Pinned,
    pub(super) grant: Operation,
    pub(super) arguments: Vec<(String, FactValue)>,
    pub(super) units: Vec<(String, Uuid)>,
}

impl Naming {
    /// The call of the kind `kind`,its trigger signed under `grant`, with `arguments`.
    #[must_use]
    pub fn of(kind: unit::Pinned, grant: Operation, arguments: &[(&str, FactValue)]) -> Self {
        Self { kind, grant, arguments: arguments.iter().map(|(each, value)| ((*each).to_owned(), value.clone())).collect(), units: Vec::new() }
    }

    /// The kind's name and the version called.
    pub(crate) fn kind(&self) -> (&str, i64) {
        (self.kind.name(), self.kind.version())
    }

    /// Every part of the call, each named with no rest pattern: the kind's name, the version, the grant claimed and the arguments, so
    /// a part added to a call does not compile until the stored form of a command (`command::bytes`) writes it.
    pub(crate) fn parts(&self) -> (&str, i64, Operation, &[(String, FactValue)]) {
        let Self { kind, grant, arguments, units: _read_by_handed } = self;
        (kind.name(), kind.version(), grant.clone(), arguments.as_slice())
    }

    /// The existing units the call hands in, each the id of the unit its parameter names: stored with the call (`command::bytes`).
    #[must_use]
    pub fn handed(&self) -> &[(String, Uuid)] {
        &self.units
    }

    /// The grant the caller's trigger is signed under.
    pub(crate) fn claimed(&self) -> Operation {
        self.grant.clone()
    }
}
