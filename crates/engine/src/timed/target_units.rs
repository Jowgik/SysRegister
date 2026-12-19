//! The units of a followed kind the wall holds.

use crate::kind_rules::act_plan::Standing;
use crate::timed::target::Target;
use base::id::Uuid;

impl Target {
    /// The units or nodes of the kind named `kind` that `standing` holds, in id order; none for a kind with no units.
    pub(super) fn pinned(self, kind: &str, standing: &impl Standing) -> Vec<Uuid> {
        // ponytail: nodes_pinned reads each node's members too; a keys-only read of the roster when a kind holds many nodes.
        let mut ids = match self {
            Self::Unit => standing.units_pinned(kind),
            Self::Node => standing.nodes_pinned(kind).into_keys().collect(),
            Self::Unitless => Vec::new(),
        };
        ids.sort_unstable();
        ids
    }
}
