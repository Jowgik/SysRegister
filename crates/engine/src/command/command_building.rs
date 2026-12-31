//! A command built step by step.

use crate::command::act_fact::ActFact;
use crate::command::changing::Changing;
use crate::command::erasing::Erasing;
use crate::command::keying::Keying;
use crate::command::origination::Origination;
use crate::command::reading::Reading;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::command::whole::Command;
use base::id::Uuid;
use base::mark::Read;
use node::fact::Ask;
use node::link::{Beginning, Held, Meeting};
use record::state::VersionRow;
use trigger::claim::Received;
use trigger::key::{KeyMeta, PublicKey};

impl Command {
    /// The act's node is asked to state this fact: a fact, or the approval of the deciding act (founder-rulings.md#transaction,
    /// answer 2: "an approval is a fact of that node"), as stated. A command is outside data: the writer turns each ask into
    /// the checked fact the node takes by its one declaration check (`Terms::node_fact`), or refuses the act.
    #[must_use]
    pub fn stating(mut self, fact: Ask) -> Self {
        self.node_facts.push(fact);
        self
    }

    /// The command's trigger states this fact, checked by the writer against the wall's declaration of its attribute.
    #[must_use]
    pub fn trigger_stating(mut self, fact: ActFact) -> Self {
        self.trigger_facts = self.trigger_facts.with(fact);
        self
    }

    /// The command's trigger is realized under the trigger kind named `name` at `version`, which describes the facts it states. The
    /// name is covered by the hash the origin signs.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn trigger_under(mut self, name: &str, version: i64) -> Result<Self, record::refusal::Refusal> {
        self.trigger_under = Realized::Kind(record::start::Under::of(name, version)?);
        Ok(self)
    }

    /// The command's action states this fact, checked by the writer against the wall's declaration of its attribute.
    #[must_use]
    pub fn action_stating(mut self, fact: ActFact) -> Self {
        self.content = self.content.action_stating(fact);
        self
    }

    /// The command's transaction is realized under the transaction kind named `name` at `version`, which describes the facts it states.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn transaction_under(mut self, name: &str, version: i64) -> Result<Self, record::refusal::Refusal> {
        self.content = self.content.transaction_under(name, version)?;
        Ok(self)
    }

    /// The command's transaction states this fact, checked by the writer against the wall's declaration of its attribute.
    #[must_use]
    pub fn transaction_stating(mut self, fact: ActFact) -> Self {
        self.content = self.content.transaction_stating(fact);
        self
    }

    /// The command read this version of a unit before it asked (docs/design.md section 2): it is applied only if the unit is still at
    /// that version when the writer takes its turn, and refused with `ReadRefusal::Moved` otherwise, having written nothing but its
    /// refusal. The version is the row an outcome or a read gave the caller, so no number is made up. The reading is in the command's
    /// hash, so what was signed is the version named.
    #[must_use]
    pub fn reading(mut self, version: &VersionRow<Read>) -> Self {
        self.content.reads.push(Reading::of(version));
        self
    }

    /// The command begins this public key for the wall's origin: the key's row is written by the act, which needs the grant for
    /// beginning a key like every act.
    #[must_use]
    pub fn beginning_key(mut self, public: PublicKey) -> Self {
        self.content.keyings.push(Keying::Begin(Box::new(public)));
        self
    }

    /// The command begins this public key for the wall's origin with the metadata its begin act records: its name, reason, tag
    /// and role, and who ordered it. The act needs the grant for beginning a key like every act, and the acting key's role must
    /// permit it.
    #[must_use]
    pub fn beginning_key_named(mut self, public: PublicKey, meta: KeyMeta) -> Self {
        self.content.keyings.push(Keying::Named { public: Box::new(public), meta: Box::new(meta) });
        self
    }

    /// The command ends the key of this id: a new row names it, and the key's own row is untouched.
    #[must_use]
    pub fn ending_key(mut self, key: Uuid) -> Self {
        self.content.keyings.push(Keying::End(key));
        self
    }

    /// The command starts this unit.
    #[must_use]
    pub fn starting(mut self, start: Starting) -> Self {
        self.content = self.content.starting(start);
        self
    }

    /// The command changes this unit.
    #[must_use]
    pub fn changing(mut self, change: Changing) -> Self {
        self.content = self.content.changing(change);
        self
    }

    /// `member` joins `node` in the command's transaction.
    #[must_use]
    pub fn joining(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.content = self.content.joining(member, node);
        self
    }

    /// `member` leaves `node` in the command's transaction.
    #[must_use]
    pub fn leaving(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.content = self.content.leaving(member, node);
        self
    }

    /// The command begins this node, its members joining it.
    #[must_use]
    pub fn beginning(mut self, node: Beginning) -> Self {
        self.content = self.content.beginning(node);
        self
    }

    /// The command begins `node`, which the link of one of its starts expands to, joining `target`, a unit of the kind `kind`.
    #[must_use]
    pub(crate) fn expanding(mut self, node: Beginning, target: Uuid, kind: &str) -> Self {
        self.content = self.content.expanding(node, target, kind);
        self
    }

    /// This command as carried by `received`, a trigger signed elsewhere: what a front does with a body it parsed and the trigger
    /// that arrived with it. The trigger is not the command's own signer's any more, so the writer holds it to the command: it
    /// is run only if the hash the origin signed is this command's hash.
    #[must_use]
    pub fn delivered(mut self, received: Received) -> Self {
        self.origination = Origination::Delivered(Box::new(received));
        self
    }

    /// This command under another origination: the one a parse of a body makes, which records the ids it issued.
    pub(crate) fn originated(mut self, origination: Origination) -> Self {
        self.origination = origination;
        self
    }

    /// The command erases `erasure` (ADR 0012 step 2): the keys of the unit's values of the facts it names are destroyed once the act
    /// is in the record. The act is the operation Erase and the writer holds each fact named to the kinds in force, refusing the act
    /// whole for a fact no kind marks sensitive (JG814). The command takes contract 15's list of erasures.
    #[must_use]
    pub fn erasing(mut self, erasure: crate::keys::Erasure) -> Self {
        self.content.erasing = std::mem::replace(&mut self.content.erasing, Erasing::Unlisted).with(erasure);
        self
    }
}
