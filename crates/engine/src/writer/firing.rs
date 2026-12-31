//! Makes the commands of the acts now due.

use super::applying::Applying;
use super::message::Pending;
use super::ticker::Ticker;
use super::time::Arrival;
use crate::command::Sent;
use crate::outcome::Outcome;
use crate::refusal::Refusal;
use crate::store::Work;
use crate::timed::refusal::Refusal as TimedRefusal;
use tokio::sync::oneshot;

impl Applying {
    /// The commands that start the acts of the scheduled kinds due at the database's clock now, each with where its outcome will
    /// be: read in a database transaction of its own, which writes nothing. Nothing is due for a wall that holds no schedule.
    ///
    /// # Errors
    /// `ReplayStartsNothing` for a writer that replays a record; the database's refusal; the refusal of a command.
    pub(super) async fn due_now(&mut self) -> Result<Due, Refusal> {
        if !matches!(self.ticker, Ticker::System(_)) {
            return Err(TimedRefusal::ReplayStartsNothing.into());
        }
        if !self.timed.schedules() {
            return Ok(Due { commands: Vec::new(), heard: Vec::new() });
        }
        let mut work = Work::begin(&self.pool, self.wall, &self.keys).await?;
        let now = work.now().await;
        let now = work.ended(now).await?;
        let mut commands = Vec::new();
        let mut heard = Vec::new();
        // The kinds read the facts the units state with each sensitive value opened (`Opening`), never the sealed bytes the rows hold.
        let wrap = self.keys.wrap_key(self.wall).await?;
        for firing in self.timed.firings(now, &crate::opening::Opening::of(&self.memory, &wrap), self.memory.kinds())? {
            let (answer, waiting) = oneshot::channel();
            commands.push(Pending { command: Sent::from(firing.command(self.wall, self.memory.kinds())?), arrival: Arrival::none(), answer });
            heard.push(waiting);
        }
        Ok(Due { commands, heard })
    }
}

/// The acts now due (`Applying::due_now`).
#[derive(Debug)]
pub struct Due {
    /// The commands that start them.
    pub(super) commands: Vec<Pending>,
    /// Where the outcome of each will be, in the commands' order.
    pub(super) heard: Vec<oneshot::Receiver<Result<Outcome, Refusal>>>,
}
