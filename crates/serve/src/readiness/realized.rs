//! What the window's acts realized under each kind.

use super::used::Used;
use engine::kind_rules::kinds::{Held, HeldKind};

/// The apps of the window under each kind: starts, nodes begun, actions, transactions and triggers.
#[derive(Debug)]
pub struct Realized {
    pub(super) starts: Vec<record::start::Under>,
    pub(super) nodes: Vec<record::start::Under>,
    pub(super) actions: Vec<record::start::Under>,
    pub(super) transactions: Vec<record::start::Under>,
    pub(super) triggers: Vec<record::start::Under>,
}

impl Realized {
    pub(super) fn used(&self, held: &Held) -> Used {
        let family = match held {
            Held::Agent(_version) => &self.starts,
            Held::Entity(_version) => &self.starts,
            Held::Membership(_version) => &self.nodes,
            Held::Operation(_version) => &self.actions,
            Held::Transaction(_version) => &self.transactions,
            Held::Trigger(_version) => &self.triggers,
        };
        let name = held.name();
        let version = held.version();
        let mut used = false;
        for under in family {
            if under.name() == name && under.version() == version {
                used = true;
            }
        }
        Used { name: String::from(name), used }
    }
}
