//! The creation of a product.

use super::standing::Standing;
use super::standings::stand;
use super::text::text;
use crate::{Front, Reply};
use base::id::{self, Uuid};
use contract::attributes::{LIVE_WALL, NAME, ORGANIZATION, PROJECT_WALL};
use contract::refusal::Refusal;
use contract::state::{self, State};
use contract::wire::{self, Environment};
use engine::command::{FactAsk, Starting};
use record::fact::Stance;
use serde_json::{Value, json};

impl Front {
    /// The wall of `founding`, when there is one, issued in `environment` and not founded yet, and signed by its developer: a live or
    /// sandbox wall of a product's creation cannot be the front's, which founds one under the project once it is sealed.
    async fn issued_of(&self, founding: Option<&wire::WallFounding>, environment: Environment) -> Result<Option<Uuid>, Refusal> {
        match founding {
            Some(held) => {
                match held.signing() {
                    wire::Signing::Developer(_founding) => {}
                    wire::Signing::Front => return Err(Refusal::WallFoundedLater),
                }
                self.issued_in(held.wall(), environment).await?;
                Ok(Some(held.wall()))
            }
            None => Ok(None),
        }
    }

    /// The wall of `founding`, when there is one, founded: its founding act's transaction.
    async fn founded_of(&self, founding: Option<wire::WallFounding>) -> Result<Option<Uuid>, Refusal> {
        match founding {
            Some(held) => {
                let wall = held.wall();
                let signed = match held.into_signing() {
                    wire::Signing::Developer(signed) => signed,
                    wire::Signing::Front => return Err(Refusal::WallFoundedLater),
                };
                Ok(Some(Refusal::applied(&self.founded(wall, *signed).await?.0)?))
            }
            None => Ok(None),
        }
    }

    /// `POST /v1/platform/products`: a product of a started developer's organization, with its project wall, founded by the developer's
    /// own key; its live wall (live database) and the developer's sandbox wall (sandbox database) too when the request carries their
    /// foundings. A wall that is to take the project's kinds (design.md 4.7) is founded under the project once the project's Agent kind
    /// is sealed, which is after the project is founded: its founding is not in this request, it comes by `add_live` and `add_member`.
    ///
    /// A body with no `project` records the product with its name and organization and founds no wall (`recorded_product`): the platform
    /// wall's record, whose walls the product's own engine founds under the same id. A body with `project` and `product` starts the
    /// product under that id, which is refused `ProductIdHeld` before any wall is founded when the engine holds it already.
    pub(crate) async fn add_product(&self, product: wire::Product) -> Result<Reply, Refusal> {
        let (developer, organization, name) = (product.developer(), product.organization(), product.name().to_owned());
        self.started_developer(developer).await?;
        match product.into_walls() {
            wire::Walls::Recorded => self.recorded_product(organization, &name).await,
            wire::Walls::Founded(founded) => self.founded_product(developer, organization, name, *founded).await,
        }
    }

    /// A product recorded without a wall: its unit states its name and organization and no wall.
    async fn recorded_product(&self, organization: Uuid, name: &str) -> Result<Reply, Refusal> {
        let platform = &self.platform;
        let opened = self.opened(platform.wall()).await?;
        let made = Starting::of_version(&platform.kinds.product)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(NAME, text(name)?, Stance::Assert))
            .stating(FactAsk::new(ORGANIZATION, state::id(organization)?, Stance::Assert));
        let _made = Refusal::applied(&opened.writer.apply(platform.command("records a product without a wall")?.starting(made.clone())).await?)?;
        Ok(Reply::ok(json!({
            "product": made.unit().to_string(),
            "name": name,
            "project_wall": Value::Null,
            "live_wall": Value::Null,
            "sandbox_wall": Value::Null,
            "foundings": {"project": Value::Null, "live": Value::Null, "sandbox": Value::Null},
        })))
    }

    /// A product founded with its project wall, under an id this engine issues or the id the body carries.
    async fn founded_product(&self, developer: Uuid, organization: Uuid, name: String, founded: wire::Founded) -> Result<Reply, Refusal> {
        // A carried id is started once, and a call that stopped is finished by the same call: the check, the keeper, the walls and the start
        // are one critical section of this front, so two requests for the same id cannot both pass the check, and the check comes before
        // any wall is founded. The product's unit is started last, so an id that states it is one whose creation ended, and its walls stand
        // active in the standings once that act applied.
        let mut standings = self.carried.write().await;
        let unit = match founded.id() {
            wire::Issue::Here => id::issue(),
            wire::Issue::Carried(carried) => {
                if !self.platform_facts(carried).await?.is_empty() {
                    return Err(Refusal::ProductIdHeld);
                }
                carried
            }
        };
        let (project_founding, live_founding, sandbox_founding, second_factor) = founded.into_walls();
        let project = project_founding.wall();
        // The project wall the front founds is checked where it is founded (`found_project`), as it may stand from a call that stopped.
        match project_founding.signing() {
            wire::Signing::Developer(_signed) => self.issued_in(project, Environment::Live).await?,
            wire::Signing::Front => {}
        }
        let live = self.issued_of(live_founding.as_ref(), Environment::Live).await?;
        let sandbox = self.issued_of(sandbox_founding.as_ref(), Environment::Sandbox).await?;
        // A project the developer signed is founded by their key; one that sent no key is founded by the front with the product's keeper,
        // the developer's two keys begun on it, and their secrets are in this reply and no other (`keys`, `keeper`).
        let (project_founded, keyed) = match project_founding.into_signing() {
            wire::Signing::Developer(signed) => (Refusal::applied(&self.founded(project, *signed).await?.0)?, None),
            wire::Signing::Front => {
                let keyed = self.found_project(unit, developer, project, wire::Act::second(second_factor, project, self.platform.wall())?).await?;
                (keyed.founding, Some(keyed))
            }
        };
        let live_founded = self.founded_of(live_founding).await?;
        let sandbox_founded = self.founded_of(sandbox_founding).await?;
        let platform = &self.platform;
        let opened = self.opened(platform.wall()).await?;
        let mut made = Starting::of_version_as(&platform.kinds.product, unit)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(NAME, text(&name)?, Stance::Assert))
            .stating(FactAsk::new(ORGANIZATION, state::id(organization)?, Stance::Assert))
            .stating(FactAsk::new(PROJECT_WALL, state::id(project)?, Stance::Assert));
        if let Some(wall) = live {
            made = made.stating(FactAsk::new(LIVE_WALL, state::id(wall)?, Stance::Assert));
        }
        let mut command = platform.command("adds a product and its developer's sandbox")?.starting(made.clone());
        if let Some(wall) = sandbox {
            command = command.starting(self.sandbox_of(made.unit(), developer, wall)?);
        }
        let _made = Refusal::applied(&opened.writer.apply(command).await?)?;
        let mut walls = vec![project];
        walls.extend(live);
        walls.extend(sandbox);
        stand(&mut standings, &walls, Standing::Active);
        let mut reply = json!({
            "product": made.unit().to_string(),
            "name": name,
            "project_wall": project.to_string(),
            "live_wall": live.as_ref().map(Uuid::to_string),
            "sandbox_wall": sandbox.as_ref().map(Uuid::to_string),
            "foundings": {"project": project_founded.to_string(), "live": live_founded.as_ref().map(Uuid::to_string), "sandbox": sandbox_founded.as_ref().map(Uuid::to_string)},
        });
        // The developer's keys, each with its secret, only in the reply of the call that made them.
        if let (Some(keyed), Value::Object(fields)) = (keyed, &mut reply) {
            let _none = fields.insert(String::from("keys"), keyed.shown);
        }
        Ok(Reply::ok(reply))
    }
}
