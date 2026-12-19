//! The place of a node's next version in its chain.

use crate::header::Header;
use crate::last::Last;
use crate::refusal::Refusal;
use crate::state::State;
use base::leaf::Field;
use base::time::{Last as TimeLast, Stamp};
use record::version;

impl<M> Header<M> {
    /// The number and the previous leaf of the version after `last`, at `time`.
    pub(crate) fn after(&self, last: &Last, time: i64) -> Result<(i64, Field<'static>), Refusal> {
        match last {
            Last::Never => Ok((version::FIRST, Field::Absent)),
            Last::Was(State { version: was, .. }) => {
                if was.wall != self.wall || was.node != self.id {
                    return Err(Refusal::VersionOfAnotherNode);
                }
                match TimeLast::was(was.time)?.admit(time)? {
                    Stamp::Taken(_admitted) => Ok((version::next(was.version)?, Field::Leaf(was.leaf))),
                    // A version before its node's last is the time unit's refusal, under its own code.
                    Stamp::WentBack(_last) => Err(base::refusal::Refusal::ClockWentBack.into()),
                }
            }
        }
    }
}
