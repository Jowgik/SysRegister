//! The hash of a retry under the ids of its ask's first attempt.

use crate::acts::Asked;
use crate::command::origination::Origination;
use crate::command::renaming::Unrenamed;
use crate::command::whole::Command;
use crate::refusal::Refusal;
use base::id::Uuid;
use trigger::Proven;

/// What a retry asks, under the first attempt's ids: the hash its origin would have signed had the retry been issued those ids, its agent
/// and its action. An ask under a used operation key is compared by it, since each attempt signs a transaction id of its own
/// (`Content::new`). Made only by `Command::rehashed`, so the hash a retry did sign cannot stand in its place.
#[derive(Debug)]
pub struct Rehashed {
    form: Form,
    agent: Uuid,
    action: Uuid,
}

/// Whether the retry has a form under the first attempt's ids.
#[derive(Debug)]
pub enum Form {
    /// It has, of this hash.
    Hashed([u8; 32]),
    /// It names an id of the first attempt beside its own, so it is another ask.
    Another,
}

impl Command {
    /// What this command, proven by `trigger`, asks under the first attempt's transaction `first`: its hash in the one encoding its origin
    /// signs (`Command::hash_of`), over the content as that attempt would have named it (`Content::under`). A command written as a body
    /// signs the body, which holds no id of an attempt, so its hash is the body's.
    ///
    /// # Errors
    /// The refusal of a part a leaf does not hold, or of an id that cannot be derived.
    pub(crate) fn rehashed(&self, trigger: &Proven, first: Uuid) -> Result<Rehashed, Refusal> {
        let form = match &self.origination {
            Origination::Written(written) => Form::Hashed(written.hash()?),
            Origination::Signs(_) | Origination::Delivered(_) | Origination::Initiated(_) => match self.content.under(first) {
                Ok(content) => Form::Hashed(self.hash_of(&content)?),
                Err(Unrenamed::NamesTheFirst) => Form::Another,
                Err(Unrenamed::Refused(refusal)) => return Err(refusal),
            },
        };
        Ok(Rehashed { form, agent: trigger.agent(), action: trigger.action() })
    }
}

impl Rehashed {
    /// Whether the first attempt, whose origin signed `asked`, asked what this retry asks.
    pub(crate) fn repeats(&self, asked: &Asked) -> bool {
        match &self.form {
            Form::Hashed(hash) => Asked::new(*hash, self.agent, self.action) == *asked,
            Form::Another => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::acts::Asked;
    use crate::command::Command;
    use base::fact::Facts;
    use base::id::{self, Uuid};
    use node::link::Beginning;
    use node::member::Member;
    use record::start::Under;
    use support::failure::{Failure, same};
    use trigger::Proven;
    use trigger::claim::{Claim, Custom, Named, Received};
    use trigger::source::{By, Caused};

    /// A node of `wall` the transaction `tx` begins at `position` with `member`.
    fn node(wall: Uuid, tx: Uuid, position: usize, member: Member) -> Result<Beginning, Failure> {
        Ok(Beginning::restored(wall, tx, position, member, &[], Vec::new(), Under::of("job", 1)?)?)
    }

    /// One attempt of an ask of `wall`, its transaction issued now.
    fn attempt(wall: Uuid, reason: &str) -> Result<Command, Failure> {
        let received = Received::restored(wall, move |_named| wall, [0_u8; 32], Custom::Absent, wall, &[0_u8; 64])?;
        Ok(Command::new(received, reason, Vec::new())?)
    }

    /// An attempt that begins two nodes, the second holding the first, and has `standing` join the first: the ids of its nodes stand in
    /// its steps and its members.
    fn nested(wall: Uuid, unit: Uuid, standing: &Beginning, reason: &str) -> Result<Command, Failure> {
        let attempt = attempt(wall, reason)?;
        let outer = node(wall, attempt.transaction(), 0, Member::Record(unit))?;
        let inner = node(wall, attempt.transaction(), 1, Member::Node(outer.id()))?;
        Ok(attempt.joining(standing, &outer).beginning(outer).beginning(inner))
    }

    /// The proven trigger of `command`, each of its ids issued now.
    fn proven(wall: Uuid, command: &Command) -> Result<Proven, Failure> {
        let named = move |name: Named| match name {
            Named::Wall => wall,
            Named::Id | Named::Agent | Named::Action => id::issue(),
        };
        let claim = Claim::started(named, command.hash()?, Custom::Key(String::from("once")))?;
        Ok(Proven::caused(claim, Caused::new("tick", 1, By::Time(1))?, 1, Facts::None)?)
    }

    /// Whether `retry` asks what `first` asked, by one agent and for one action.
    fn repeats(wall: Uuid, retry: &Command, first: &Command) -> Result<bool, Failure> {
        let trigger = proven(wall, retry)?;
        let asked = Asked::new(first.hash()?, trigger.agent(), trigger.action());
        Ok(retry.rehashed(&trigger, first.transaction())?.repeats(&asked))
    }

    /// Two attempts of one ask sign two hashes, and the second under the first's transaction has the first's; another reason has not.
    #[test]
    fn correct_a_retry_that_begins_nodes_has_the_first_attempts_hash_under_its_transaction() -> Result<(), Failure> {
        let (wall, unit) = (id::issue(), id::issue());
        let standing = node(wall, id::issue(), 0, Member::Record(unit))?;
        let first = nested(wall, unit, &standing, "an ask")?;
        let retry = nested(wall, unit, &standing, "an ask")?;
        same("the two attempts sign one hash", &(retry.hash()? == first.hash()?), &false)?;
        same("the retry under the first's transaction is the first ask", &repeats(wall, &retry, &first)?, &true)?;
        same("an attempt under its own transaction is itself", &repeats(wall, &first, &first)?, &true)?;
        let other = nested(wall, unit, &standing, "another ask")?;
        same("another reason is the first ask", &repeats(wall, &other, &first)?, &false)
    }

    /// The same command by another agent or for another action is another ask.
    #[test]
    fn correct_the_same_command_by_another_agent_or_action_is_another_ask() -> Result<(), Failure> {
        let wall = id::issue();
        let (first, retry) = (attempt(wall, "an ask")?, attempt(wall, "an ask")?);
        let trigger = proven(wall, &retry)?;
        let rehashed = retry.rehashed(&trigger, first.transaction())?;
        let signed = first.hash()?;
        same("the same agent and action", &rehashed.repeats(&Asked::new(signed, trigger.agent(), trigger.action())), &true)?;
        same("another agent", &rehashed.repeats(&Asked::new(signed, id::issue(), trigger.action())), &false)?;
        same("another action", &rehashed.repeats(&Asked::new(signed, trigger.agent(), id::issue())), &false)
    }

    /// A later ask that begins a node and has a member join the node the first ask began is another ask: renamed, both nodes would be one.
    #[test]
    fn correct_an_ask_that_names_the_first_attempts_node_beside_its_own_is_another_ask() -> Result<(), Failure> {
        let (wall, unit) = (id::issue(), id::issue());
        let standing = node(wall, id::issue(), 0, Member::Record(unit))?;
        let first = attempt(wall, "an ask")?;
        let begun = node(wall, first.transaction(), 0, Member::Record(unit))?;
        let first = first.joining(&standing, &begun).beginning(begun.clone());
        let later = attempt(wall, "an ask")?;
        let own = node(wall, later.transaction(), 0, Member::Record(unit))?;
        let later = later.joining(&standing, &begun).beginning(own);
        same("a join of the first attempt's node is the first ask", &repeats(wall, &later, &first)?, &false)
    }
}
