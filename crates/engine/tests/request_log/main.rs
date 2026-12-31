//! The request log (defects row 142; founder, 2026-12-21: "we mustn't have any file or memory. we must have db"): a line appended
//! under a wall is read back by that wall, by a second engine over the same database as a restarted front reads it, and never by
//! another wall. Each check runs on a real Postgres (`DATABASE_URL`) and returns `Result<(), Failure>` (no assert macro, clippy.toml).

use base::id::{self, Uuid};
use base::mark::Read;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use fixture::{Lane, World, lane, recorded, run, unsigned};
use std::collections::BTreeSet;
use std::sync::Arc;
use store::request_log::{Client, Head, Request, RequestLine, Used};
use support::failure::Failure;

/// The latest lines a read takes, as the front's telemetry read takes them.
const LATEST: u64 = 256;

/// A request a proof proved, answered with `status`.
fn request(status: u16) -> Request {
    let head = Head::of(String::from("GET"), Some(String::from("GET /v1/walls/{wall}/telemetry")), Client::Named(String::from("sdk/1")));
    Request::of(id::issue(), head, status, 700, id::issue(), id::issue(), Used::Within { count: 1, limit: 10 })
}

/// The wall of `writer` opened by a second engine over the same database, as a restarted front opens it.
async fn reopened(lane: &Lane, writer: &Writer) -> Result<(Walls, Writer), Failure> {
    let header = recorded(&lane.walls, writer).await?;
    let service: Arc<dyn engine::keys::KeyService> = lane.keys.clone();
    let second = Walls::connect(&lane.url, 2, service, unsigned()).await?;
    let again = second.open(&header, Clock::System).await?;
    Ok((second, again))
}

/// The request ids `lines` hold, each line checked to be of `wall`.
fn ids_of(lines: &[RequestLine<Read>], wall: Uuid) -> Result<BTreeSet<Uuid>, Failure> {
    let mut ids = BTreeSet::new();
    for line in lines {
        if line.wall() != wall {
            return Err(Failure::unequal("the wall of a line read from a wall's log", &wall, &line.wall()));
        }
        let _new = ids.insert(line.request().id());
    }
    Ok(ids)
}

#[test]
fn audited_a_line_is_appended_and_read_back_whole_after_a_restart() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let mut world = World::describing();
        let writer = lane.found(&mut world, Clock::System).await?;
        let (first, second) = (request(200), request(403));
        lane.walls.log_request(&writer, first.clone()).await?;
        lane.walls.log_request(&writer, second.clone()).await?;
        let (restarted, again) = reopened(&lane, &writer).await?;
        let lines = restarted.request_log(&again, LATEST).await?;
        let read: Vec<&Request> = lines.iter().map(RequestLine::request).collect();
        if read.len() != 2 || !read.contains(&&first) || !read.contains(&&second) {
            return Err(Failure::unequal("the lines a restarted engine read, the two appended", &[&first, &second], &read));
        }
        match lines.as_slice() {
            [newest, oldest] if newest.at() >= oldest.at() => Ok(()),
            other => Err(Failure::unequal("the order the lines are read in", &"the newest first", other)),
        }
    })
}

#[test]
fn isolated_a_walls_log_holds_its_own_lines_alone() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let (mut a, mut b) = (World::describing(), World::describing());
        let (writer_a, writer_b) = (lane.found(&mut a, Clock::System).await?, lane.found(&mut b, Clock::System).await?);
        let (of_a, of_b) = (request(200), request(200));
        lane.walls.log_request(&writer_a, of_a.clone()).await?;
        lane.walls.log_request(&writer_b, of_b.clone()).await?;
        let read_a = ids_of(&lane.walls.request_log(&writer_a, LATEST).await?, writer_a.wall())?;
        let read_b = ids_of(&lane.walls.request_log(&writer_b, LATEST).await?, writer_b.wall())?;
        if read_a != BTreeSet::from([of_a.id()]) || read_b != BTreeSet::from([of_b.id()]) {
            return Err(Failure::unequal("the lines each wall reads, its own alone", &([of_a.id()], [of_b.id()]), &(read_a, read_b)));
        }
        Ok(())
    })
}
