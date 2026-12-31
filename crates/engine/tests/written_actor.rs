//! A written command read from stored bytes keeps its signing agent through `Sent::signed` without decoding its body with wall kinds.
//! No assert macro (clippy.toml).

use base::id::{self, Uuid};
use engine::command::{Sent, Unparsed};
use support::failure::Failure;
use trigger::claim::{Custom, Received};

#[test]
fn enforced_a_written_sent_command_yields_its_signing_agent_without_kinds() -> Result<(), Failure> {
    let wall: Uuid = id::issue();
    let received = Received::restored(wall, move |_named| wall, [0_u8; 32], Custom::claimed(id::issue()), id::issue(), &[0_u8; 64])?;
    let unparsed = Unparsed::new(received.clone(), Vec::new());
    let sent = Sent::Written(Box::new(unparsed));
    let actor = sent.signed()?.claim().agent();
    if actor != received.claim().agent() {
        return Err(Failure::missing("the written command's signing agent", &actor));
    }
    Ok(())
}
