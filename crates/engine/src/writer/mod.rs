//! The wall's writer (founder-rulings.md#transaction, "2. W1": one writer per wall). One tokio task per wall receives typed
//! commands on a channel and applies each, in arrival order, in one database transaction: the trigger is proven against the
//! origin's keys at the writer's time, its custom key is read (answer 4), the act begins its node (answer 2), and the act is
//! planned and checked by the units' own functions and written with its action and memberships, or only its refusal is. An act
//! has one trigger, one action and one transaction (docs/design.md, section 4.2). The writer's time is the database's time,
//! read on the batch's own connection just before the batch is sent (`store::database_time`), or a replayed record's, admitted by
//! `base::time::Last::admit` against the wall's last time (Decided 2026-11-13d, founder-rulings.md#the-test: "db time.",
//! "replay."). A caller gets a typed outcome; a failure of the database rolls the command back and is its `Err`.
//!
//! An attempt whose trigger is not proven writes nothing of its own: the writer counts it in memory by its refusal and writes
//! the counts to the attempts table with its next batch that writes an act, or on its timer of one minute when no such batch
//! comes (`crate::attempts`, Decided 2026-11-15c). A writer that crashes loses the counts it has not written yet.

pub mod administered;
mod acting;
pub mod again;
pub mod answer;
pub mod applying;
pub mod arrived;
pub mod ask;
pub mod begin;
pub mod blockers;
pub mod carried;
pub mod carries;
pub mod clock;
pub mod close;
pub mod commit;
pub mod decide;
pub mod decided;
pub mod door;
pub mod effect;
pub mod erase;
pub mod erased_rows;
mod erasing;
pub mod fault;
pub mod finish;
pub mod firing;
pub mod followed;
pub mod founding;
pub mod given;
pub mod granted_act;
pub mod heard;
pub mod job;
pub mod judged_act;
pub mod launch;
pub mod looking;
pub mod looped;
pub mod message;
pub mod open;
pub mod order;
pub mod origin;
pub mod pipe;
pub mod precheck;
pub mod proved;
mod read_acts;
pub mod recording;
pub mod recovery;
pub mod refused;
pub mod released;
pub mod reload;
mod retired;
pub mod reveal;
pub mod rewind;
pub mod replaying;
pub mod run;
pub mod scope;
pub mod sealing;
pub mod send;
pub mod snap;
pub mod stage;
pub mod start;
pub mod strike;
pub mod ticker;
pub mod ticking;
pub mod time;
pub mod timer;
pub mod unproven;
pub mod waits;
pub mod withheld;
pub mod write;
pub mod written;

pub use applying::{Applying, Reading};
pub use clock::Clock;
pub use decided::{Carries, Decided};
pub use door::{Asking, Running, Writer};
pub use fault::{Failed, Fault, Faulted};
pub use granted_act::GrantedAct;
pub use heard::{Collecting, Heard, Unheard};
pub use judged_act::JudgedAct;
pub use looking::Looking;
pub use message::{Control, Envelope, Pending};
pub use precheck::Precheck;
pub use snap::Snap;
pub use ticker::Ticker;
pub use timer::{Left, Timer};
pub use waits::Wait;
pub use write::{Ask, Firing};
pub use written::Written;
