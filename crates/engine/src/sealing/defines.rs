//! Which row defines which key of its commit's reach.

use super::reached::Reached;
use base::id::Uuid;
use base::mark::Read;
use record::version;
use transaction::Header;

/// A row whose cells define keys of its commit's reach, with what each is a key of: the one statement of which row gives which key,
/// read by the reach of a commit (`Reach::of`) and by the writer as it keeps a row (`Hung::defined`).
pub(super) trait Defines {
    /// The keys this row defines.
    fn defines(&self) -> Vec<(Reached, Uuid)>;
}

/// A transaction's header defines its transaction and its trigger.
impl Defines for Header<crate::cause::Cause, Read> {
    fn defines(&self) -> Vec<(Reached, Uuid)> {
        vec![(Reached::Transaction, self.id()), (Reached::Trigger, self.trigger())]
    }
}

/// An action defines itself.
impl Defines for action::Row<Read> {
    fn defines(&self) -> Vec<(Reached, Uuid)> {
        vec![(Reached::Action, self.id())]
    }
}

/// A node's first version defines the node it begins, an act's node and a node a request begins alike; a later version defines none.
impl Defines for node::VersionRow<Read> {
    fn defines(&self) -> Vec<(Reached, Uuid)> {
        if self.version() == version::FIRST { vec![(Reached::Node, self.node())] } else { Vec::new() }
    }
}
