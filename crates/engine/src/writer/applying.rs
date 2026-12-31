//! What a wall's writer task holds.

use super::fault::Faulted;
use super::heard::{Collecting, Heard, Unheard};
use super::pipe::Pipe;
use super::ticker::Ticker;
use super::timer::Timer;
use crate::attempts::Attempts;
use crate::keys::KeyService;
use crate::memory::Memory;
use crate::refusal::Refusal;
use crate::sealing::Tips;
use crate::sealing::held::HeldUnit;
use crate::timed::Timed;
use crate::walls::Anchor;
use base::id::Uuid;
use base::time::Last;
use sqlx::postgres::PgPool;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};
use tokio::sync::watch;
use trigger::key::KeySet;

/// How the writer reads its wall: whole, or around the rows whose tags the audit found failing, with the units they touch held out
/// (design.md section 11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    /// The audit found no row failing its tag.
    Whole,
    /// The audit found a row failing its tag: the writer reads around such rows and decides from the rest.
    AroundFailing,
}

/// What a wall's writer task holds: the connections, the key service, the anchor it audits against, its clock, the time of the last
/// transaction, the tips of the wall's chain of blocks (founder-rulings.md#hash-and-seal) and of its log of refusal units, and the units held out after a row failed its tag or its
/// seal (design.md section 11).
#[derive(Debug)]
pub struct Applying {
    pub(super) wall: Uuid,
    /// Where the task sets the refusal it stopped on, shared with its callers (`Running::gone`).
    pub(super) stopped: Arc<OnceLock<Refusal>>,
    pub(super) pool: PgPool,
    pub(super) keys: Arc<dyn KeyService>,
    pub(super) ticker: Ticker,
    pub(super) last: Last,
    pub(super) tip: Tips,
    pub(super) anchor: Anchor,
    pub(super) held: BTreeMap<Uuid, HeldUnit>,
    /// The acts that have a row failing its tag or the seal, as the audit found them: with `held`, the hold the trigger kinds are read under.
    pub(super) failing: BTreeSet<Uuid>,
    /// The unproven attempts counted and not yet written, and the timer that writes them when no batch does (Decided 2026-11-15c).
    pub(super) attempts: Attempts,
    pub(super) timer: Timer,
    /// How the writer reads its wall since the last audit.
    pub(super) reading: Reading,
    pub(super) memory: Memory,
    pub(super) origin: Arc<KeySet>,
    /// Where the origin keys are published to the callers of the wall (`Writer::origin`).
    pub(super) published: watch::Sender<Arc<KeySet>>,
    /// The kinds of trigger in force that carry no key, and what each has started (`crate::timed`).
    pub(super) timed: Timed,
    /// How many of the commands waiting are decided one to a batch: a batch the database refused is decided again that way, so the
    /// command whose rows it refuses is the one answered with the refusal.
    pub(super) solo: usize,
    /// The connections the wall's batches are sent on, and the batches in flight on them.
    pub(super) pipe: Pipe,
    /// The answers of the batches that have committed, not yet given.
    pub(super) heard: Vec<Heard>,
    /// The batch a command failed in, while the batches before it end.
    pub(super) fault: Faulted,
    /// How many answers had nobody waiting for them, or the refusal of counting them (`told`).
    pub(super) unheard: Unheard,
    /// The `Due` orders whose acts are not all answered yet (`answer`).
    pub(super) collecting: Vec<Collecting>,
    /// The erasures of the applied acts decided and not yet committed, by transaction: their keys are destroyed once the act's batch
    /// commits (ADR 0012, Atomicity), and they are dropped with a batch that does not (`rewind`).
    pub(super) erasing: BTreeMap<Uuid, crate::keys::ErasureAct>,
    /// The erasures of committed acts whose keys may still stand, derived from the record (`read_acts`) and joined by those of each batch
    /// that commits: destroyed before the act is answered, and kept to be destroyed again at the next turn when the key service refused
    /// (`destroy_committed`).
    pub(super) unerased: Vec<crate::keys::ErasureAct>,
    /// The wall's effects and outbox rows, rebuilt from the append-only tables at the writer's start and kept by its own appends.
    pub(super) effects: crate::effect::Effects,
    /// The kept effect events table of the wall's database, made at the writer's start.
    pub(super) effect_events: crate::kept::Table<crate::effect::EffectEventRow>,
    /// The kept outbox events table of the wall's database, made at the writer's start.
    pub(super) outbox_events: crate::kept::Table<crate::effect::OutboxEventRow>,
}
