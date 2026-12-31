//! The counting of one answered request.

use super::entry::Entry;
use super::kept::Telemetry;
use super::proof::Proof;
use super::seen::Seen;
use super::wall_count::WallCount;
use base::id::Uuid;
use base::time::{Clock as _, System};
use hyper::StatusCode;

impl Entry {
    /// The entry of the request `id` the front saw as `seen`, answered now with `status`.
    pub(super) fn answered(id: Uuid, seen: &Seen, status: StatusCode) -> Self {
        Self {
            id,
            at: System::of().now(),
            method: seen.method.clone(),
            route: seen.route.clone(),
            status: status.as_u16(),
            took: System::of().instant().duration_since(seen.began),
            of: seen.of().cloned(),
            client: seen.client.clone(),
        }
    }
}

impl Telemetry {
    /// One answered request counted: on the wall its first proof proved, or under none; each proof it presented on the wall it proved
    /// or named. A request a proof proved has its lines in the request log of the database (`Front::logged_lines`); only a request no
    /// proof proved is kept in this memory's own list.
    pub(super) async fn record(&self, entry: Entry, seen: &Seen) {
        let over_limit = seen.over_limit();
        let mut walls = self.walls.lock().await;
        let wall = match entry.of.as_ref() {
            Some(caller) => Some(caller.wall()),
            None => seen.named_wall(),
        };
        let count = walls.entry(wall).or_insert_with(WallCount::new);
        count.request(&entry, over_limit);
        match wall {
            None => count.logged(entry),
            Some(_proven) => {}
        }
        for proof in &seen.proofs {
            match proof {
                Proof::Proven { caller, used } => walls.entry(Some(caller.wall())).or_insert_with(WallCount::new).proven(caller, used),
                Proof::Refused { wall, code } => walls.entry(*wall).or_insert_with(WallCount::new).refused(code),
            }
        }
    }
}
