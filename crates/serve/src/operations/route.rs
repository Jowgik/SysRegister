//! The route that totals the environments' acts.

use super::answers::{EnvironmentOperationsAnswer, OperationsAnswer, ProductOperationsAnswer};
use super::asked::OperationsAsked;
use super::tally::{Came, Tally, add_code, codes_shown};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::counted;
use serde_json::json;
use std::collections::BTreeMap;

impl Front {
    /// `GET /v1/platform/operations`: the acts of one page of the environments this front serves over the window, on the portal's order.
    /// A wall the front could not open is listed with the code of its refusal and is in no total, so one that cannot be read neither
    /// hides nor stops the others.
    ///
    /// # Errors
    /// The request's refusals; the refusals of reading the platform wall and the walls' records.
    pub(crate) async fn operations(&self, query: Option<&str>) -> Result<Reply, Refusal> {
        let asked = OperationsAsked::parse(query)?;
        let (after, before) = asked.window.around()?;
        let found = self.environments(asked.after, asked.page.wanted()?).await?;
        let (placed, next) = asked.page.cut(found, |each| each.wall.to_string());
        let (mut all, mut codes) = (Came::none(), BTreeMap::new());
        let mut products: BTreeMap<Uuid, Came> = BTreeMap::new();
        let mut environments = Vec::with_capacity(placed.len());
        for each in placed {
            let (tally, unread) = match self.opened(each.wall).await {
                Ok(opened) => (self.tallied(&opened, after, before).await?, None),
                Err(refusal) => (Tally::none(), Some(String::from(refusal.code()))),
            };
            all = all.with(&tally.all)?;
            let product = products.entry(each.product).or_insert(Came::none());
            *product = product.with(&tally.all)?;
            for (code, acts) in &tally.codes {
                add_code(&mut codes, code, *acts)?;
            }
            let (agents, beyond) = tally.agents()?;
            environments.push(EnvironmentOperationsAnswer {
                product: each.product.to_string(),
                wall: each.wall.to_string(),
                environment: String::from(each.place.word()),
                unread,
                accepted: counted(tally.all.accepted)?,
                refused: counted(tally.all.refused)?,
                codes: codes_shown(&tally.codes)?,
                agents,
                agents_beyond: counted(beyond)?,
            });
        }
        let mut summed = Vec::with_capacity(products.len());
        for (product, came) in products {
            summed.push(ProductOperationsAnswer { product: product.to_string(), accepted: counted(came.accepted)?, refused: counted(came.refused)? });
        }
        Ok(Reply::ok(json!(OperationsAnswer {
            from: contract::answer::utc_text(asked.window.from())?,
            to: contract::answer::utc_text(asked.window.to())?,
            total: counted(all.total()?)?,
            accepted: counted(all.accepted)?,
            refused: counted(all.refused)?,
            codes: codes_shown(&codes)?,
            products: summed,
            environments,
            next,
        })))
    }
}
