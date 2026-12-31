//! Starts a wall's writer.

use super::applying::{Applying, Reading};
use super::clock::Clock;
use super::door::{Asking, Running, Writer};
use super::fault::Faulted;
use super::heard::Unheard;
use super::pipe::Pipe;
use super::ticker::Ticker;
use super::timer::Timer;
use crate::attempts::Attempts;
use crate::keys::KeyService;
use crate::memory::Memory;
use crate::refusal::Refusal;
use crate::sealing::Tips;
use crate::timed::Timed;
use crate::walls::Anchor;
use base::id::Uuid;
use base::limits::WALL_WAITING_COMMANDS;
use base::time::Last;
use sqlx::postgres::PgPool;
use store::kept::First;
use store::stored::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use tokio::sync::{Mutex, mpsc, watch};
use trigger::key::KeySet;

impl Writer {
    /// Start the wall's writer from the wall's last transaction time and the tip of its chain: it takes commands until it
    /// is closed or every handle is dropped.
    ///
    /// # Errors
    /// The refusal of reading the wall's memory and origin keys. A row that fails its tag is left out of what is read and the wall
    /// is audited: the units it touches are held out and the writer starts (design.md section 11).
    pub(crate) async fn start(pool: PgPool, keys: Arc<dyn KeyService>, anchor: Anchor, wall: Uuid, clock: Clock, last: Last, tip: Tips) -> Result<Self, Refusal> {
        let (inbox, commands) = mpsc::channel(WALL_WAITING_COMMANDS);
        let timer = Timer::of(&clock);
        let pipe = Pipe::new(&pool)?;
        let ticker = Ticker::of(clock, &pool)?;
        let time = match &ticker {
            Ticker::System(time) => Asking::Database(time.clone()),
            Ticker::Replay(_times) => Asking::Replay,
        };
        let first = Arc::new(KeySet::of::<base::mark::Read>(wall, &[], &[])?);
        let (published, origin) = watch::channel(Arc::clone(&first));
        let stopped = Arc::new(OnceLock::new());
        let effect_events = crate::kept::made::<crate::effect::EffectEventRow>(&pool).await?;
        let outbox_events = crate::kept::made::<crate::effect::OutboxEventRow>(&pool).await?;
        let held_effects = effect_events.read(First::Index, [Cell::Id(wall)]).await?;
        let held_outbox = outbox_events.read(First::Index, [Cell::Id(wall)]).await?;
        let effects = crate::effect::Effects::loaded(wall, held_effects, held_outbox)?;
        let mut applying = Applying {
            wall,
            stopped: Arc::clone(&stopped),
            pool,
            keys,
            ticker,
            last,
            tip,
            anchor,
            held: BTreeMap::new(),
            failing: BTreeSet::new(),
            attempts: Attempts::none(wall),
            timer,
            reading: Reading::Whole,
            memory: Memory::empty(wall)?,
            origin: first,
            published,
            timed: Timed::empty(wall),
            solo: 0,
            pipe,
            heard: Vec::new(),
            fault: Faulted::Clear,
            unheard: Unheard::Counted(0),
            collecting: Vec::new(),
            erasing: BTreeMap::new(),
            unerased: Vec::new(),
            effects,
            effect_events,
            outbox_events,
        };
        applying.reload().await?;
        // The kinds of trigger in force and the erasures whose keys may still stand are read from the record the wall holds, so a writer
        // that starts again on a wall holds them; the first turn of its loop destroys those keys before it takes a command.
        applying.read_acts().await?;
        let running = Arc::new(Running { inbox, handle: Mutex::new(Some(tokio::spawn(applying.run(commands)))), stopped, closed: AtomicBool::new(false) });
        Ok(Self { wall, running, origin, time })
    }
}
