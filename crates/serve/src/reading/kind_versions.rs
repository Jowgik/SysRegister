//! The route that reads a kind's versions and the kinds it and others name.

use crate::kinds::{KindAnswer, KindVersionAnswer, KindVersionsAnswer, Naming, named_kinds, named_shown};
use crate::page_asked::PageAsked;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Act;
use engine::kind_rules::row::Declaration;
use serde_json::json;
use trigger::claim::Received;

impl Front {
    /// `GET /v1/walls/{wall}/kinds/{kind}/versions`: one page of the versions of the kind the wall's acts carried, latest first, each as
    /// the kinds route shows a kind, with the kinds it names; and the kinds of the wall in force that name it. A kind names another by its
    /// name alone, so a dependency is on the kind and not on one version of it.
    ///
    /// # Errors
    /// `KindUnknown` when no act of the wall carried the kind; the page's refusals, `QueryCursorUnread` for an `after` that is no version;
    /// the refusals of the reads.
    pub(crate) async fn kind_versions(&self, wall: Uuid, kind: &str, received: Received, query: Option<&str>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _scope = self.proven(&opened, &received).await?.scope(Vec::new()).await?;
        let page = PageAsked::parse(query)?;
        let below: Option<i64> = match page.after() {
            Some(text) => Some(text.parse().map_err(|_unwhole| Refusal::QueryCursorUnread)?),
            None => None,
        };
        let carriages = self.carriages(&opened).await?;
        let carried: Vec<(&Declaration, Uuid, Act)> = carriages.versions_of(kind)?.into_iter().rev().filter(|(declaration, _transaction, _act)| below.is_none_or(|version| declaration.version() < version)).collect();
        let (held, next) = page.cut(carried, |(declaration, _transaction, _act)| declaration.version().to_string());
        let (declared, labels) = (self.standing(&opened).await?, self.labels(&opened).await?);
        let mut versions = Vec::with_capacity(held.len());
        for (declaration, transaction, act) in held {
            versions.push(KindVersionAnswer {
                declared: KindAnswer::of(declaration.held(), transaction, act, Naming::of(&declared, &labels))?,
                depends_on: named_shown(declaration.held()),
            });
        }
        let in_force = carriages.in_force(wall)?;
        let mut dependents = Vec::new();
        for name in carriages.names() {
            if named_kinds(in_force.in_force(name).ok_or(Refusal::KindUnknown)?).contains_key(kind) {
                dependents.push(String::from(name));
            }
        }
        Ok(Reply::ok(json!(KindVersionsAnswer { wall: wall.to_string(), kind: String::from(kind), versions, dependents, next })))
    }
}
