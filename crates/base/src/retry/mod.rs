//! A retry, stated once for every site that makes one (docs/CLEANUP.md, Phase 4): a failure that may be met again is a case of a closed
//! enum of its own (`Retryable`), which names its `Policy`, and `Tries` counts the tries against that policy's bound. Any other failure is
//! no case of the enum, so its site returns it at once and a refusal is never tried again. Tries that ran out are `Exhausted`, which
//! holds the last failure. Nothing here waits: the site waits the time it is given, on its own clock.

pub mod exhausted;
pub mod policy;
pub mod retryable;
pub mod tries;

pub use exhausted::Exhausted;
pub use policy::Policy;
pub use retryable::Retryable;
pub use tries::Tries;
