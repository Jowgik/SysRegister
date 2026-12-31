//! A request's proofs proven before it is served, each proven caller counted.

use crate::caller::Unproved;
use crate::front::Front;
use crate::reply::Reply;
use crate::request::Parsed;
use crate::route::door::Door;
use crate::telemetry;
use contract::refusal::Refusal;

impl Front {
    /// The request proven, counted, then served: the one place a request is proven and counted, each proof it carries once (the proofs
    /// `Parsed::proofs` names for its route, so no route is served unproven or uncounted), whatever the request carries (a deploy's acts
    /// are one request). A proof that holds makes a `caller::Caller`, which is all the count takes, under the limit of its key's
    /// environment (ADR 0005 section 6); a proof that does not hold is answered at once and counted for nobody. Each proof's end is
    /// seen here for the telemetry: one that held with its key's use of the limit, one that did not with its code, on the wall it named
    /// only when the front holds that wall.
    ///
    /// # Errors
    /// The refusals of a proof that does not hold; `RequestsOverLimit` when a proven key has made its limit this second;
    /// `WallOfAnotherProduct` when the path names the wall under a product it is not of, judged once the proofs held, so a stranger
    /// learns nothing of whose a wall is; the served request's refusals.
    pub(crate) async fn entered(&self, parsed: Parsed, door: Door, seen: &mut telemetry::Seen) -> Result<Reply, Refusal> {
        for presented in parsed.proofs(self.platform.wall())? {
            let named = presented.wall();
            match self.proved(presented).await {
                Ok(caller) => {
                    let used = self.limited(&caller).await?;
                    seen.proven(&caller, &used);
                    match used {
                        telemetry::Used::Within { .. } | telemetry::Used::Unlimited { .. } => {}
                        telemetry::Used::Over { .. } => return Err(Refusal::RequestsOverLimit),
                    }
                }
                Err(Unproved::Refused(refusal)) => {
                    seen.refused(self.held(named).await, refusal.code());
                    return Err(refusal);
                }
                Err(Unproved::Unproven(refusal)) => {
                    seen.refused(self.held(named).await, refusal.code());
                    return parsed.unproven(refusal);
                }
            }
        }
        match door {
            Door::Product { product, wall } => {
                if self.product_of(wall).await? != Some(product) {
                    return Err(Refusal::WallOfAnotherProduct);
                }
            }
            Door::Unnamed => {}
        }
        Box::pin(self.served(parsed, seen)).await
    }
}
