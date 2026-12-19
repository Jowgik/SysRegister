//! The recording of one answered request.

use super::entry::Entry;
use super::kept::Telemetry;
use super::proof::Proof;
use super::seen::Seen;
use super::wall_count::WallCount;
use base::id::Uuid;
use hyper::StatusCode;

impl Telemetry {
    /// One answered request recorded: on the wall its first proof proved, or under none; each proof it presented on the wall it
    /// proved or named.
    pub(super) async fn record(&self, id: Uuid, seen: Seen, status: StatusCode) {
        let at = std::time::SystemTime::now();
        let (of, over_limit, took) = (seen.of(), seen.over_limit(), seen.began.elapsed());
        let entry = Entry { id, at, method: seen.method, route: seen.route, status: status.as_u16(), took, of, client: seen.client };
        let mut walls = self.walls.lock().await;
        walls.entry(of.map(|(wall, _key, _agent)| wall)).or_insert_with(WallCount::new).request(&entry, over_limit);
        for proof in &seen.proofs {
            match proof {
                Proof::Proven { wall, key, agent, used } => walls.entry(Some(*wall)).or_insert_with(WallCount::new).proven(*key, *agent, used),
                Proof::Refused { wall, code } => walls.entry(*wall).or_insert_with(WallCount::new).refused(code),
            }
        }
    }
}
