//! The grants a content makes.

use crate::command::content::Content;
use crate::command::founds::Founds;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Content {
    /// The grant nodes the content begins, as the rows of the grant nodes table of `wall`.
    pub(crate) fn grant_rows(&self, wall: Uuid) -> Vec<crate::grant::Row> {
        self.grants.iter().map(|(node, (operation, scope))| crate::grant::Row::of(wall, *node, operation.clone(), scope.clone())).collect()
    }

    /// The grants the content creates after founding, as the gate decides them: each grant node it begins, with its operation and
    /// the scope it is within (a read grant's scope is what it opens). Empty for a founding act, which the gate decides by the grants
    /// it begins itself.
    pub(crate) fn created(&self) -> Vec<crate::grant::Created> {
        if !matches!(self.founds, Founds::Not) {
            return Vec::new();
        }
        self.grants.values().map(|(operation, scope)| crate::grant::Created::of(operation.clone(), scope.clone())).collect()
    }

    /// The grant nodes the content begins with `agent` among their first members, as rows of `wall`: the grants the agent
    /// holds as the act is made, which the gate reads for a founding act.
    pub(crate) fn granted_to(&self, wall: Uuid, agent: Uuid) -> BTreeMap<Uuid, crate::grant::Row> {
        let member = node::member::Member::Record(agent);
        self.links
            .begun()
            .iter()
            .filter(|node| node.begins_with(&member))
            .filter_map(|node| self.grants.get(&node.id()).map(|(operation, scope)| (node.id(), crate::grant::Row::of(wall, node.id(), operation.clone(), scope.clone()))))
            .collect()
    }
}
