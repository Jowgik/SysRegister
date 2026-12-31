//! The holding of a token key's terms to the wall they are for.

use super::terms::Terms;
use crate::{Front, Opened};
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::grant::Row;
use engine::kind_rules::kinds::{Held, HeldKind};
use engine::read::Read;
use std::collections::BTreeSet;
use store::stored::Cell;
use unit::records::Sensitivity;

impl Front {
    /// `terms` held to the wall `opened`: the kind is an agent kind in force that describes both facts and marks the subject sensitive, so no
    /// user's subject is ever stored in the clear (design.md section 10), and every role is a grant node of the wall. The fact that keeps
    /// the ID token, when the terms name one, is held to the same mark, so the token is sealed and can be erased (ADR 0012), and is not the
    /// subject's own fact, whose value the token would take the place of.
    ///
    /// # Errors
    /// `TokenKeyKindUnfit`; `NodeUnknown` for a role that is no grant node of the wall; the refusals of the reads.
    pub(super) async fn held_to_wall(&self, opened: &Opened, terms: &Terms) -> Result<(), Refusal> {
        let kinds = self.carriages(opened).await?.in_force(opened.writer.wall())?;
        match kinds.in_force(&terms.settings.kind) {
            Some(held @ Held::Agent(_))
                if held.mark(terms.issuer_fact).is_some()
                    && held.mark(terms.subject_fact) == Some(Sensitivity::Sensitive)
                    && terms.token_fact.is_none_or(|token| token != terms.subject_fact && held.mark(token) == Some(Sensitivity::Sensitive)) => {}
            Some(_unfit) => return Err(Refusal::TokenKeyKindUnfit),
            None => return Err(Refusal::TokenKeyKindUnfit),
        }
        let roles: BTreeSet<_> = terms.roles.iter().copied().collect();
        let named = Read::<Row<Marked>>::of()?.among(store::grant::Column::Node, roles.iter().map(|role| Cell::Id(*role)).collect());
        let nodes: Vec<Row<Marked>> = self.walls(&opened.environment).select(&opened.writer, &named).await?;
        if nodes.len() == roles.len() { Ok(()) } else { Err(Refusal::NodeUnknown) }
    }
}
