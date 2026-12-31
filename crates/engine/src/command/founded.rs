//! The founding act made a command.

use crate::command::act_fact::ActFacts;
use crate::command::automation::{Automating, Automation};
use crate::command::content::Content;
use crate::command::declare::Declare;
use crate::command::founding::Founding;
use crate::command::founds::Founds;
use crate::command::realized::Realized;
use crate::command::whole::Command;

impl TryFrom<Founding> for Command {
    type Error = crate::refusal::Refusal;

    /// The founding act as a command: a grant node begun by the first agent for each operation granted, each under the id
    /// the trigger's wall, the act's transaction and the node's position give, then the agent's start.
    ///
    /// # Errors
    /// The node unit's refusal of a grant node's id (`Beginning::by`).
    fn try_from(founding: Founding) -> Result<Self, Self::Error> {
        let Founding { origination, reason, agent, kind, grants, automation, declarations } = founding;
        let wall = origination.wall();
        let content = Content::new(reason, Vec::new());
        // The grant nodes are numbered in one run: the first agent's, then the automation agent's, so no position is summed. Each case
        // of the automation is built whole, so no automation agent is held as an Option.
        let mut content = match automation {
            Automating::Agent(Automation { agent: automated, grants: automated_grants }) => {
                let founds = Founds::Automated(automated.unit());
                let granted = grants.into_iter().map(|grant| (&agent, grant)).chain(automated_grants.into_iter().map(|grant| (&automated, grant)));
                let mut content = content.grant_nodes(wall, granted)?.starting(agent).starting(automated);
                content.founds = founds;
                content
            }
            Automating::None => {
                let mut content = content.grant_nodes(wall, grants.into_iter().map(|grant| (&agent, grant)))?.starting(agent);
                content.founds = Founds::Wall;
                content
            }
        };
        for fact in kind {
            content = content.action_stating(fact);
        }
        for fact in declarations {
            content.declarations.push(Declare::Fact(fact));
        }
        Ok(Self { origination, trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts: Vec::new(), content, stored: None })
    }
}
