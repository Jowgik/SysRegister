//! Is what the definitions make for a project.

use crate::definitions::declared::Declared;
use base::id::Uuid;
use engine::declaration::fact::FactDeclaration;
use std::collections::BTreeMap;

/// What the definitions make for a project: every fact declaration once, in the order the file first names them, and every kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled {
    pub(super) declarations: Vec<FactDeclaration>,
    /// Where each declared attribute stands among the declarations and the name the file gives it, which a declaring act states beside
    /// the declaration: the one keyed index of the declarations.
    pub(super) places: BTreeMap<Uuid, (usize, String)>,
    pub(super) kinds: Vec<Declared>,
    /// Each kind's rank in the deploy, in the kinds' order: how many kinds of the file its chain of inner kinds holds, itself included
    /// (`deploy_order::ranked`), made once from the same kinds by the one door that makes a `Compiled`.
    pub(super) ranks: Vec<usize>,
    /// Every measure the kinds name, once, each with the name the file gives it, in the order the file first names them.
    pub(super) measures: Vec<(Uuid, String)>,
}

impl Compiled {
    /// The name the file gives the fact of `attribute`, which every declaration of the file has.
    #[must_use]
    pub fn name_of(&self, attribute: Uuid) -> Option<&str> {
        self.places.get(&attribute).map(|(_at, name)| name.as_str())
    }

    /// The declaration of the fact of `attribute`, when the file declares it.
    #[must_use]
    pub fn declaration_of(&self, attribute: Uuid) -> Option<&FactDeclaration> {
        self.places.get(&attribute).and_then(|(at, _name)| self.declarations.get(*at))
    }

    /// The measures the file's kinds hold value in, each once, as the id the project's naming gives it and the name the file writes.
    #[must_use]
    pub fn measures(&self) -> &[(Uuid, String)] {
        &self.measures
    }

    /// The fact declarations, each attribute once.
    #[must_use]
    pub fn declarations(&self) -> &[FactDeclaration] {
        &self.declarations
    }

    /// The kinds.
    #[must_use]
    pub fn kinds(&self) -> &[Declared] {
        &self.kinds
    }
}
