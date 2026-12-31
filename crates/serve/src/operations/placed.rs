//! Which product a held wall is an environment of.

use crate::Front;
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, PROJECT_WALL, SANDBOX_WALL};
use contract::refusal::Refusal;
use std::ops::Bound;

/// What a wall is to its product.
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum Place {
    /// The wall of the product's definitions.
    Project,
    /// The product's live environment.
    Live,
    /// A sandbox of the product.
    Sandbox,
}

impl Place {
    /// The place's one word on the wire.
    pub(super) const fn word(&self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Live => "live",
            Self::Sandbox => "sandbox",
        }
    }
}

/// A wall this front holds, the product it is of and what it is to it.
#[derive(Debug)]
pub struct Placed {
    pub(super) wall: Uuid,
    pub(super) product: Uuid,
    pub(super) place: Place,
}

impl Front {
    /// At most `wanted` walls this front holds, open or refused at their open, that the platform wall states of a product, in the order
    /// of their ids past `after`. A wall of no product, the platform wall among them, is no environment and is passed over. The map of
    /// walls is copied and let go before the platform wall is read.
    ///
    /// # Errors
    /// The refusals of reading the platform wall; as `place_of`.
    pub(super) async fn environments(&self, after: Option<Uuid>, wanted: usize) -> Result<Vec<Placed>, Refusal> {
        let from = match after {
            Some(wall) => Bound::Excluded(wall),
            None => Bound::Unbounded,
        };
        let held: Vec<Uuid> = self.opened.lock().await.range((from, Bound::Unbounded)).map(|(wall, _opened)| *wall).collect();
        let mut placed = Vec::new();
        for wall in held {
            if placed.len() >= wanted {
                break;
            }
            // The routes give a wall to one product, so the map holds one product or none (`products_of_wall`).
            let Some(product) = self.products_of_wall(wall).await?.into_keys().next() else { continue };
            placed.push(Placed { wall, product, place: self.place_of(wall).await? });
        }
        Ok(placed)
    }

    /// What `wall`, a wall of a product, is to it: the project, live or sandbox wall the platform wall states it as.
    ///
    /// # Errors
    /// `WallUnknown` for a wall the platform wall states as none of the three; the refusals of reading the platform wall.
    async fn place_of(&self, wall: Uuid) -> Result<Place, Refusal> {
        for (attribute, place) in [(PROJECT_WALL, Place::Project), (LIVE_WALL, Place::Live), (SANDBOX_WALL, Place::Sandbox)] {
            if !self.units_stating(attribute, wall).await?.is_empty() {
                return Ok(place);
            }
        }
        Err(Refusal::WallUnknown)
    }
}
