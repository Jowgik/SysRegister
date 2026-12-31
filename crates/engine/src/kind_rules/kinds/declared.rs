//! Takes a version a project declares.

use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::kept::Kept;
use crate::kind_rules::kinds::standing::Standing;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;

impl WallKinds {
    /// These kinds with `row` in force, when the declaration is the next version of its kind: version 1 of a kind not yet
    /// declared, or the one after the version in force, of the same class, with a body its class reads. `self` is left as it
    /// was, so a caller judges a declaration before it holds it.
    ///
    /// # Errors
    /// `BodyMalformed`, `VersionRepeated` for a version at or below the one in force, `VersionNotNext` for a version past the
    /// next, `ClassChanged` for another class than the kind's.
    pub fn declared<M>(&self, row: &Declaration<M>) -> Result<Self, Rule> {
        let held = row.held().clone();
        let prior = self.in_force.get(row.name());
        match prior {
            Some(was) if was.held.class() != held.class() => return Err(Rule::ClassChanged),
            Some(was) if row.version() <= was.held.version() => return Err(Rule::VersionRepeated),
            Some(_) | None => {}
        }
        let next = record::version::next_after(prior.map(|kept| kept.held.version())).map_err(Rule::from)?;
        if row.version() != next {
            return Err(Rule::VersionNotNext);
        }
        // A state a version marked final cannot gain an outgoing step in any later version.
        let mut closed = match prior {
            Some(kept) => kept.closed.clone(),
            None => std::collections::BTreeSet::new(),
        };
        for state in &closed {
            if held.has_outgoing(state) {
                return Err(Rule::Unit(unit::refusal::Refusal::FinalStateReopened));
            }
        }
        closed.extend(held.final_states());
        let project = self.project_after(row)?;
        let mut in_force = self.in_force.clone();
        let _kept = in_force.insert(row.name().to_owned(), Kept { standing: Standing::declared(&held.class()), held, ends: self.ends_of(row.name()), closed });
        Ok(Self { wall: self.wall, project, in_force })
    }
}
