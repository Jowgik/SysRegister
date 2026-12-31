//! The move of walls in the front's memory of the standings.

use super::standing::Standing;
use base::id::Uuid;
use std::collections::BTreeMap;

// The standings: where each wall a product states stands (its project, live and sandbox walls), as the product's STATE fact on the
// platform wall says it (ADR 0011). The platform wall's record is their one home; the map is the front's memory of it (design.md 8:
// "Decisions read memory, never the database"), read from the record when the front starts (`Front::standings_loaded`) and moved by the
// acts that move the record: a product's walls stated, its closing and its closed. It is held in `Front::carried`; `stand` moves it and
// `admit` reads it.

/// Each of `walls` standing as `standing` in `standings`.
pub(super) fn stand(standings: &mut BTreeMap<Uuid, Standing>, walls: &[Uuid], standing: &Standing) {
    for wall in walls {
        let _before = standings.insert(*wall, standing.clone());
    }
}
