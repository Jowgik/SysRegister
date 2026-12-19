//! Tells a command that touches a nesting loop.

use super::applying::Applying;
use crate::command::Command;
use base::id::Uuid;
use node::member::Member;

impl Applying {
    /// Whether `command` touches a node whose stored members form a nesting loop: the nodes its changes name and the nodes its
    /// links name as members, read against the roster's held-out loops. It reads the roster the audit vouched for, never the
    /// database, and names no loop itself.
    pub(super) fn touches_looped(&self, command: &Command, agent: Uuid) -> bool {
        let mut named = command.acting(agent);
        for member in command.content().links().members() {
            match member {
                Member::Node(node) => {
                    let _new = named.insert(node);
                }
                Member::Record(_) | Member::Trigger(_) | Member::Action(_) | Member::Transaction(_) => {}
            }
        }
        self.memory.roster().loops_among(&named)
    }
}
