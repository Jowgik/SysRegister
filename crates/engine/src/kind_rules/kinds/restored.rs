//! Rebuilds the kinds of a wall from the versions it carried.

use crate::kind_rules::carried::Act;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;
use base::id::Uuid;

impl WallKinds {
    /// The kinds a wall's carried versions rebuild, as the wall holds them once their acts are written: each kind's versions in the
    /// order of their number, the last held, and only the versions the wall moved to usable. A project's versions run 1, 2, 3 and are
    /// definitions (design.md 4.7: "a wall of definitions with no business data"); a wall's moves are any rising run of them, so one
    /// order of number is the order of the acts.
    ///
    /// # Errors
    /// The first rule a version breaks, as `declared` or `moved`.
    pub fn restored<M>(wall: Uuid, rows: &[Declaration<M>]) -> Result<Self, Rule> {
        let mut ordered: Vec<&Declaration<M>> = rows.iter().collect();
        ordered.sort_by(|left, right| (left.name(), left.version()).cmp(&(right.name(), right.version())));
        let kinds = ordered.into_iter().try_fold(Self::of(wall), |kinds, row| match row.act() {
            Act::Declared => kinds.declared(row),
            Act::Moved => kinds.moved(row),
        })?;
        Ok(kinds.settled())
    }
}
