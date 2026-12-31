//! The renewal of a product's keys at its restore (ADR 0017).

use super::closing::Closing;
use crate::Front;
use crate::deploy::Target;
use crate::keys::Made;
use crate::platform::sandbox_held::SandboxHeld;
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::Value;
use std::collections::BTreeSet;
use trigger::key::KeyMeta;

impl Front {
    /// The keys of the developer who holds the keys of `product`, renewed on its walls `seated` (ADR 0017, point 3: "a restored product gets
    /// new keys, its old keys stay ended"): for each environment, every key the product states for it ended on the environment's wall and
    /// on the project wall, then one made, stated, begun on both as a new key is (`new_key`) and shown once. A key made for another member
    /// of the product is theirs and stands: the order shows its answer to the owner, who could not hand a member theirs. A key an earlier
    /// call made and that stopped before its answer is among those ended.
    ///
    /// # Errors
    /// The refusals of reading the walls and of each act.
    pub(crate) async fn keys_renewed(&self, product: Uuid, seated: &Closing) -> Result<Vec<Value>, Refusal> {
        let (keeper, seats) = match seated {
            Closing::Wallless => return Ok(Vec::new()),
            Closing::Seated { keeper, seats } => (keeper, seats),
        };
        let of_members: BTreeSet<Uuid> = self.sandboxes(product).await?.iter().filter(|sandbox| sandbox.developer() != keeper.holder()).map(SandboxHeld::wall).collect();
        let mut members = BTreeSet::new();
        for (opened, seat) in seats {
            if of_members.contains(&opened.writer.wall()) {
                members.extend(self.begun_by(opened, seat).await?);
            }
        }
        let listed = self.product_key_ids(product).await?;
        let held = self.product_keys(product).await?;
        let project = self.opened(keeper.project()).await?;
        let mut renewed = Vec::new();
        for target in [Target::Sandbox, Target::Production] {
            let mut on = Vec::new();
            if let Some(wall) = self.environment_wall(&held, product, &target).await? {
                on.push(self.opened(wall).await?);
            }
            on.push(project.clone());
            for (of, key) in &listed {
                if *of == target && !members.contains(key) {
                    for opened in &on {
                        self.ended(opened, keeper, *key).await?;
                    }
                }
            }
            let made = Made::drawn(&target, KeyMeta::new(keeper.holder(), "restored key", "restores the product's keys", "service", "read-write")?)?;
            let half = made.half();
            self.keys_stated(product, &[(target, half.key())]).await?;
            for opened in &on {
                self.begun(opened, keeper, std::slice::from_ref(&half)).await?;
            }
            renewed.push(made.shown(keeper.project())?);
        }
        Ok(renewed)
    }
}
