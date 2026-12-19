//! Declares on an entity's body the links its kind writes.

use crate::definitions::Fault;
use crate::definitions::kind_file::KindFile;
use crate::names::Names;

impl KindFile {
    /// The entity `body` declaring the links its kind writes, each through the kind unit's own door.
    ///
    /// # Errors
    /// `FactNameMalformed` for a field named otherwise than a fact is (`Names::attribute` is the one reading of that name); the kind
    /// unit's refusal, passed whole (`LinkRepeated`, a name a column does not hold).
    pub(crate) fn linking(&self, mut body: unit::records::Entity, names: &Names) -> Result<unit::records::Entity, Fault> {
        for link in self.link_files() {
            let _named = names.attribute(&link.field).map_err(|refused| refused.fault())?;
            body = body.linked_in(&link.field, &link.kind, &link.through, &link.state, link.need()).map_err(Fault::Kind)?;
        }
        Ok(body)
    }
}
