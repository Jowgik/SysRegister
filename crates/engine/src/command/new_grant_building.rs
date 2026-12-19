//! A new grant built clause by clause, holder by holder.

use crate::command::new_grant::NewGrant;
use crate::grant;
use node::link::Held;

impl NewGrant {
    /// The grant within `clause` too: for a read grant, a `Fields` clause names an attribute it opens, over the units its holder owns
    /// or holds authority over. The gate holds the scope to what the creator holds (`grant::Decision::decide`).
    #[must_use]
    pub fn within(mut self, clause: grant::Clause) -> Self {
        self.scope = self.scope.within(clause);
        self
    }

    /// `holder` holds the grant too.
    #[must_use]
    pub fn with(mut self, holder: &impl Held) -> Self {
        self.others.push(holder.member());
        self
    }
}
