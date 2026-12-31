//! What every engine test shares: a fresh database made through the migrator, the origin's keys and a signed trigger, the
//! commands the tests send, the image of every table read back through the units' own types, and the checks of an outcome by
//! its exact variant. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each test makes a database of its own on it.

use engine::walls::Walls;
use engine::writer::{Clock, Writer};

use std::sync::Arc;
use support::failure::Failure;
pub(crate) use fixture::outcome::{applied, ok, refused, run};
pub(crate) use fixture::lane::fresh;
pub(crate) use fixture::world::World;
pub(crate) use fixture::sealed::{Sealed};


/// The engine of the walls of some worlds on one fresh database, its key service and its url.
#[derive(Debug, Clone)]
pub(crate) struct Lane {
    pub(crate) walls: Arc<Walls>,
}

impl Lane {
    /// Found `world` as a project on `clock`: as `fixture::lane::found_project`.
    pub(crate) async fn found_project(&self, world: World, clock: Clock) -> Result<(World, Writer, fixture::ProjectWall), Failure> {
        fixture::lane::found_project(&self.walls, world, clock).await
    }

    /// Found a wall of `world` under `project` on `clock`: as `fixture::lane::found_under`, the project that holds the agent kind the
    /// one given (design.md 4.7).
    pub(crate) async fn found_under(&self, project: &fixture::ProjectWall, world: &mut World, clock: Clock) -> Result<Writer, Failure> {
        fixture::lane::found_under(&self.walls, project, world, clock).await
    }
}

impl Lane {

}

pub(crate) async fn lane() -> Result<Lane, Failure> {
    lane_of(16).await
}

/// A lane whose pool holds `connections`.
pub(crate) async fn lane_of(connections: u32) -> Result<Lane, Failure> {
    let (walls, _url, _keys) = fresh(connections).await?;
    Ok(Lane { walls: Arc::new(walls) })
}

