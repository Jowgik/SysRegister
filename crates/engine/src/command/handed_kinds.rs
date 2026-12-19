//! The kinds of the units a content's call hands in.

use crate::command::content::Content;
use crate::command::realized::Realized;
use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;

impl Content {
    /// The existing units the call's unit arguments name, each with the name of the unit kind its parameter declares, read from the
    /// held kind (`Naming::handed_kinds`), or `Realized::Generic` for a content that calls no kind.
    ///
    /// # Errors
    /// As `Naming::handed_kinds`.
    pub(crate) fn handed_kinds<'k>(&self, kinds: &'k WallKinds) -> Result<Realized<Vec<(Uuid, &'k str)>>, crate::kind_rules::refusal::Rule> {
        match &self.calling {
            Realized::Kind(naming) => Ok(Realized::Kind(naming.handed_kinds(kinds)?)),
            Realized::Generic => Ok(Realized::Generic),
        }
    }
}
