//! The joining of a developer to a product.

use super::sandbox_held::{SandboxHeld, SandboxStanding};
use super::standing::Standing;
use super::standings::stand;
use super::stated::Stated;
use crate::{Front, Reply};
use base::id::Uuid;
use contract::attributes::{PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use serde_json::{Value, json};

impl Front {
    /// `POST /v1/platform/products/{product}/members`: a started developer joins a product; their sandbox wall is founded. A product closing
    /// or closed is refused before anything (ADR 0011), and so is one stopped (ADR 0017) and the wall of a member removed (`MemberRemoved`).
    pub(crate) async fn add_member(&self, product: Uuid, member: wire::Member) -> Result<Reply, Refusal> {
        let developer = member.developer();
        self.started_developer(developer).await?;
        let mut standings = self.carried.write().await;
        let facts = self.active_product(product).await?;
        match Stated::of(&facts, PROJECT_WALL) {
            Stated::Value(_wall) => {}
            Stated::Unstated => return Err(Refusal::ProductUnknown),
        }
        let sandbox = member.into_sandbox();
        let wall = sandbox.wall();
        let held = self.sandboxes(product).await?;
        // The wall of a sandbox whose member was removed is joined by nobody again: its keys are ended.
        if held.iter().any(|sandbox| sandbox.wall == wall && sandbox.standing == SandboxStanding::Removed) {
            return Err(Refusal::MemberRemoved);
        }
        // The sandbox wall the developer signed is founded by their key; one that sent no key is founded by the front with the product's
        // keeper, the engine's own act (`found_sandbox`), so the developer's sandbox and the Sandbox key made for them are the engine's.
        // A wall the keeper founded already is the developer's sandbox, and the join sent again answers it and states nothing twice.
        let (wall, founded, key) = match sandbox.into_signing() {
            wire::Signing::Developer(signed) => {
                self.issued_in(wall, Environment::Sandbox).await?;
                (wall, Refusal::applied(&self.founded(wall, *signed).await?.outcome)?, None)
            }
            wire::Signing::Front => {
                let wall = match SandboxHeld::latest_of(&held, developer) {
                    Some(existing) => existing,
                    None => wall,
                };
                let sandbox = self.found_sandbox(product, developer, wall).await?;
                (wall, sandbox.founding, sandbox.key)
            }
        };
        // The sandbox's unit is started once the wall is founded; the same wall asked for again, by a sender whose answer was lost, is
        // answered again and starts no second one.
        if self.units_stating(SANDBOX_WALL, wall).await?.is_empty() {
            let platform = &self.platform;
            let opened = self.opened(platform.wall()).await?;
            let _joined = Refusal::applied(&opened.writer.apply(platform.command("a developer joins a product")?.starting(self.sandbox_of(product, developer, wall)?)).await?)?;
            stand(&mut standings, &[wall], &Standing::Active);
        }
        let mut reply = json!({"product": product.to_string(), "developer": developer.to_string(), "sandbox_wall": wall.to_string(), "founding": founded.to_string()});
        if let (Some(key), Value::Object(fields)) = (key, &mut reply) {
            let _none = fields.insert(String::from("key"), key);
        }
        Ok(Reply::ok(reply))
    }
}
