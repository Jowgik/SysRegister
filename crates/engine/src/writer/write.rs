//! Writes one command's act in the batch's sheet.

use super::applying::Applying;
use super::decided::{Carries, Decided};
use super::precheck::Precheck;
use super::written::Written;
use crate::acts::{Recorded, Standing};
use crate::cause::Cause;
use crate::command::{Command, Content, Started};
use crate::declaration::fact::{CheckedFact, CheckedFacts};
use crate::grant::{Decision, Request};
use crate::kind_rules::refusal::Rule as KindRule;
use crate::outcome::Outcome;
use crate::plan::Admitted;
use crate::recorded::row::CommandRow;
use crate::refusal::Refusal;
use crate::refusal_units::RefusalUnitRow;
use crate::repeat::RepeatRow;
use crate::sealing::Commit;
use crate::sealing::held;
use crate::sheet::Sheet;
use crate::timed::refusal::Refusal as TimedRefusal;
use action::operation::Level;
use base::fact::Facts;
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::refusal::Refusal as UnitRefusal;
use base::time::Stamp;
use node::refusal::Refusal as NodeRefusal;
use std::collections::BTreeMap;
use store::stored::Sink;
use trigger::Proven;

/// Whether a trigger the writer started for a kind stands with its kind (`Timed::admit`): admitted, or refused for a fact its call
/// names that the unit lacks (JG1414), the one refusal of a firing that is recorded as an act's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Firing {
    /// The trigger is no firing, or its kind admits it.
    Stands,
    /// The unit lacks a fact the call names.
    FactMissing,
}

/// Where an ask stands once its trigger is proven and its key read: it runs, its node stating these facts, or one rule refuses
/// it as a whole and the refusal is recorded (founder-rulings.md#transaction, answer 4).
#[derive(Debug, Clone)]
pub enum Ask {
    /// The act is run; its node states these facts, each held to what the wall declares.
    Run(Vec<CheckedFact>),
    /// The ask is refused as a whole, by this cause.
    Refused(Cause),
}

impl Applying {
    /// Decides `command` and writes its act: the one way an act's outcome leaves the writer, first, repeated or a retry's, each refused
    /// move naming every unit and node that blocks it (design.md 4.7: "the refusal names each one"): a first refusal's from its record,
    /// a repeat's by `Memory::answered`.
    ///
    /// # Errors
    /// As `decided`, and the refusals of `Memory::answered`.
    pub(super) fn write(&mut self, sheet: &mut Sheet, command: &Command, checked: &Precheck) -> Result<Written, Refusal> {
        let opened = if command.stored().is_some() { Some(self.planning(command, sheet.wrap())?) } else { None };
        let command = match &opened {
            Some(planning) => planning,
            None => command,
        };
        let written = self.decided(sheet, command, checked)?;
        self.memory.answered(command, written)
    }

    /// The command decided and its act written, or what was recorded of the ask before: the outcome as its record holds it, a first
    /// refusal's units among it. `write` is its one caller and gives a repeat, whose row holds no unit, what blocks its ask.
    ///
    /// # Errors
    /// A failure of the engine, or a refusal of the act that is no act's: the whole command is rolled back.
    fn decided(&mut self, sheet: &mut Sheet, command: &Command, checked: &Precheck) -> Result<Written, Refusal> {
        let recording = self.ticker.recording()?;
        let stamp = self.ticker.next(sheet.reading(), self.last.clone())?;
        let time = match stamp {
            Stamp::Taken(time) | Stamp::WentBack(time) => time,
        };
        let (trigger_facts, trigger_facts_stand) = self.trigger_facts_held(command);
        // A trigger the writer started for a kind is held to the kind first: in force, at that version, the kind's own agent, and a due
        // time that is the kind's next and has come. A writer starts only such acts; a stored command that holds another is refused.
        // A kind's act on a unit that lacks a fact the call names is refused for it (JG1414) and the refusal is recorded: it is the one
        // refusal of a firing that is an act's, since the cause stands and the trigger is the wall's own.
        let firing = match command.started() {
            Started::ByKind(initiated) => match self.timed.admit(initiated, time, &crate::opening::Opening::of(&self.memory, sheet.wrap()), command.content()) {
                Ok(()) => Firing::Stands,
                Err(TimedRefusal::FactMissing) => Firing::FactMissing,
                Err(other) => return Err(other.into()),
            },
            Started::ByOrigin => Firing::Stands,
        };
        let trigger_facts_stand = match firing {
            Firing::FactMissing => Err(Cause::Kind(KindRule::Firing(TimedRefusal::FactMissing))),
            Firing::Stands => trigger_facts_stand,
        };
        let proven = match checked {
            Precheck::Checked(checked) => command.proved(checked, &self.origin, time, trigger_facts, self.memory.kinds()),
            Precheck::Whole => command.received_under(self.memory.kinds()).verify(&self.origin, time, trigger_facts),
            Precheck::Refused(refusal) => Err(refusal.clone()),
        };
        let trigger = match proven {
            Ok(trigger) => trigger,
            Err(refusal) => return self.unproven(refusal, time),
        };
        // The trigger's id and custom key (founder-rulings.md#trigger-and-action, "B is ok."; #transaction, answer 4), decided
        // from memory: the same ask under a used trigger id or key returns what was recorded and writes nothing; another ask
        // under a used trigger id is refused with nothing written; a value-moving ask with no key, or a key with another ask, is
        // a recorded refusal. Every fact the node is asked to state becomes the checked fact it takes by the one check before
        // the node is written (founder-rulings.md#atoms-and-units: "not checked fails my enforced test."; Decided 2026-11-15d,
        // (6)); a fact refused refuses the ask.
        let ask = match self.memory.used().standing(&trigger, command, time)? {
            Standing::Repeat(outcome) => return Ok(Written::Nothing(outcome)),
            // The kind is judged first (above): a firing on a unit that lacks a fact its call names, under a trigger id another ask
            // holds, is a stored firing changed after it was written, since the writer issues its own ids fresh. Its kind's refusal is
            // the answer, as each other refusal of `admit` is, with nothing written; the used id's code would hide why it is refused.
            Standing::Unrecorded(_used) if firing == Firing::FactMissing => return Err(TimedRefusal::FactMissing.into()),
            Standing::Unrecorded(refusal) => return self.unproven(refusal, time),
            Standing::Refuse(cause) => Ask::Refused(cause),
            // A command whose trigger is proven is refused, and the refusal recorded, when the clock went back or when it touches
            // a unit held out (bar 10: every refusal shows who, under which action, and why).
            Standing::Free if stamp == Stamp::WentBack(time) => Ask::Refused(Cause::Unit(UnitRefusal::ClockWentBack)),
            // A node whose stored members form a loop is held out: a command that touches it, as the node or as a member that
            // is a node, is refused with the node atom's own code and never reads the loop (docs/design.md section 11;
            // founder-rulings.md#place, "A").
            Standing::Free if self.touches_looped(command, trigger.agent()) => Ask::Refused(Cause::Node(NodeRefusal::NodeLoop)),
            // A unit held out is refused with the reason it is held: a store behind the anchored head and one disagreeing with
            // it each have their own code, and every other failing row the wall's one held code (design.md:161-162).
            Standing::Free => match held::Hold::of(&self.held, &self.failing).refusal(&command.acting(trigger.agent())) {
                Some(denied) => Ask::Refused(Cause::Held(denied)),
                None => match trigger_facts_stand {
                    Err(cause) => Ask::Refused(cause),
                    Ok(()) => match self.memory.node_facts(self.wall, command.stated()) {
                        Ok(checked) => Ask::Run(checked),
                        Err(cause) => Ask::Refused(cause),
                    },
                },
            },
        };
        // The writer expands a call from the declaration version its wall holds (docs/design.md, section 4.2): the change set of a call is
        // the operation's own expansion, made here from its arguments, and a call a caller gave a change set is refused. A kind it does
        // not hold, a version not in force or arguments that do not meet its parameters cannot be expanded and are refused with their cause.
        // An ask already refused is not expanded: its refusal is the answer, and no refusal of an expansion is made to be dropped.
        let expanded;
        let (content, ask) = match ask {
            Ask::Run(stated) => {
                expanded = command.content().expanded(self.memory.kinds(), time);
                match &expanded {
                    Ok(done) => (done, Ask::Run(stated)),
                    Err(cause) => (command.content(), Ask::Refused(cause.clone())),
                }
            }
            refused @ Ask::Refused(_) => (command.content(), refused),
        };
        // Every act has a decision of the gate, a refused one included (docs/design.md, section 6, step 4).
        let decided = match ask {
            Ask::Run(stated) => self.decide(&trigger, command, content, time, stated, sheet.wrap())?,
            Ask::Refused(cause) => self.refused_whole(&trigger, content, time, cause)?,
        };
        if let Some(answered) = self.repeated(&decided, &trigger, command, content, sheet, time)? {
            return Ok(answered);
        }
        // What a first refusal of a move names is read here, once, before anything of the act is kept, and written with its rows.
        let agent = trigger.agent();
        let named = self.memory.refusal_names(agent, command, &decided, time, &recording)?;
        let act = decided.begin(trigger, &command.trigger_kind()?,content.called_under(self.memory.kinds()), Level::Unit, content)?;
        // The grant nodes an applied act began are the engine's rows (`grant::Row`), written with the act; a refused act begins none.
        let grants = match &decided {
            Decided::Applied(..) => content.grant_rows(self.wall),
            Decided::Refused(..) => Vec::new(),
        };
        // The act's membership changes are taken into the roster before any row of it is written: an act applies whole or is
        // refused whole, so a change the roster refuses refuses the act with nothing written (core-rules.md, atomicity).
        self.memory.absorb(act.changes())?;
        let commit = Self::open(sheet, &act, &grants, &decided)?;
        // The command is stored whole with the act it made, in the act's own database transaction (docs/design.md, section 9).
        // The stored command holds no plaintext personal value (design.md section 10): the sensitive attributes of the kinds in
        // force are sealed by the wall's wrapping key before the command's bytes are written.
        let row = {
            let wrap = sheet.wrap();
            CommandRow::of_sealed(act.transaction().header(), command, wrap, &crate::command::bytes::Marks::of(self.memory.kinds()))?
        };
        sheet.put(&row)?;
        let units = RefusalUnitRow::all(act.transaction().header(), named)?;
        units.iter().try_for_each(|unit| sheet.put(unit))?;
        let commit = commit.naming(units.iter().map(RefusalUnitRow::leaf).collect::<Result<Vec<_>, _>>()?);
        self.memory.keep(&act, &grants);
        self.keep_applied(&decided, content, act.transaction().header().id(), agent)?;
        // The versions the act made wait for the batch's one update of the wall's root (`close`; docs/design.md, section 8).
        self.memory.stage_versions(decided.versions())?;
        let header = act.transaction().header();
        self.memory.acted(agent, content.called_under(self.memory.kinds()), header);
        let outcome = match header.outcome() {
            transaction::outcome::Outcome::<Cause>::Applied => Outcome::applied(header, decided.versions()),
            transaction::outcome::Outcome::<Cause>::Refused(cause) => Outcome::refused(header, cause, &units),
        };
        // A retry of this ask is answered from memory with the outcome its record holds (docs/design.md, section 8): the
        // trigger is spent with its act's own rows, inside the batch, so a rolled-back batch reloads memory without it.
        self.memory.spend(act.trigger().proven(), Recorded::Answered { outcome: Outcome::recorded(header, decided.versions(), &units), transaction: header.id() })?;
        Ok(Written::Rows { outcome, commit, last: time })
    }

    /// A refusal an act of `agent` already had, by the same operation and the same cause with no applied act of the agent
    /// between, is recorded by one repeat row, with its command whole, and nothing else (Decided 2026-11-14b, A and B); none when
    /// the act is not a repeated refusal.
    ///
    /// # Errors
    /// The repeat row's sealing, the sheet's refusal of its row, or the commit's refusal of its block.
    fn repeated(&mut self, decided: &Decided, trigger: &Proven, command: &Command, content: &Content, sheet: &mut Sheet, time: i64) -> Result<Option<Written>, Refusal> {
        let Decided::Refused(transaction, _decision) = decided else {
            return Ok(None);
        };
        let transaction::outcome::Outcome::<crate::cause::Cause>::Refused(cause) = transaction.header().outcome() else {
            return Ok(None);
        };
        let agent = trigger.agent();
        let called = content.called_under(self.memory.kinds());
        let Some(history) = self.memory.refusal_history(agent, called.clone(), cause.clone()) else {
            return Ok(None);
        };
        let row = RepeatRow::of(trigger.wall(), trigger.id(), time, history.first(), command, sheet.wrap(), &crate::command::bytes::Marks::of(self.memory.kinds()))?;
        sheet.put(&row)?;
        // The repeat is a recorded attempt in the refusal owner, never a second refusal act: its count rises and its last time
        // moves, while the first refusal's transaction stays the history's first.
        let Some(history) = self.memory.repeated_attempt(agent, &called, &cause, time)? else {
            return Err(Refusal::ActWithoutAction);
        };
        let outcome = Outcome::repeated(&row, cause, history);
        // A retry of this ask is answered from memory with the outcome kept here (docs/design.md, section 8).
        self.memory.spend(trigger, Recorded::Answered { outcome: outcome.clone(), transaction: command.transaction() })?;
        Ok(Some(Written::Rows { outcome, commit: Commit::repeat(&row)?, last: time }))
    }

    /// The trigger's facts as they are written, and whether they stand. They are held to the wall's declarations by the one check, and
    /// to the trigger's own rule of one value per attribute (`Facts::in_order`), before the trigger is made, so a proven trigger is
    /// never refused for its facts: a trigger whose facts are refused is written with none, and the refusal refuses the ask and is
    /// recorded (founder-rulings.md#transaction, answer 4). A trigger that is not proven writes nothing.
    fn trigger_facts_held(&self, command: &Command) -> (CheckedFacts, Result<(), Cause>) {
        match self.memory.admitted(self.wall, command.trigger_facts()) {
            Admitted::Checked(checked) => match Facts::from(checked.clone()).in_order() {
                Ok(_ordered) => (checked, Ok(())),
                Err(repeated) => (CheckedFacts::None, Err(Cause::Trigger(repeated.into()))),
            },
            Admitted::Refused(cause) => (CheckedFacts::None, Err(cause)),
        }
    }

    /// The refused transaction of an ask one rule refuses as a whole by `cause`, with the gate's decision for it.
    ///
    /// # Errors
    /// The transaction atom's refusal of the refused transaction.
    fn refused_whole(&self, trigger: &Proven, content: &Content, time: i64, cause: Cause) -> Result<Decided, Refusal> {
        let given = Self::given(&self.memory, content, trigger.agent());
        let reads = if given.is_empty() { Vec::new() } else { self.memory.read_grants_of(trigger.agent()) };
        let needed = content.needed(self.memory.kinds());
        let acting = super::acting::acting_meta(trigger, &self.memory)?;
        let role = acting.as_ref().map(trigger::key::KeyMeta::role);
        let decision = Decision::decide::<Read, Lent>(content.called_under(self.memory.kinds()), &needed, &self.memory.held_by(trigger.agent()), &BTreeMap::new(), self.memory.founded(), role, &Request::of(&given, &content.links().begun_facts(), &[], &reads));
        Ok(Decided::Refused(Self::refusal(trigger, content, time, cause)?, decision))
    }

    /// Keeps what an applied act, the transaction `tx` by `agent`, puts in force for the acts after it; a refused act keeps nothing.
    ///
    /// # Errors
    /// The refusal of the wall's keys as memory holds them (`Memory::origin_keys`), or of a count of its nodes' members
    /// (`Memory::keep_kinds`, `Memory::count_act`): the batch is dropped and the wall read again.
    fn keep_applied(&mut self, decided: &Decided, content: &Content, tx: Uuid, agent: Uuid) -> Result<(), Refusal> {
        if let Decided::Applied(granted, _stated, _decision, carried, timed, erasing) = decided {
            // The act's erasures wait for its batch to commit: the act is the record, and the keys are destroyed after it (ADR 0012,
            // Atomicity).
            if !erasing.is_empty() {
                let _earlier = self.erasing.insert(tx, crate::keys::ErasureAct::of(tx, erasing.clone()));
            }
            // The trigger kinds the act declared, and the wall's automation agent its founding act started, were judged and numbered before
            // the act was written (`decide`); they are in force from its time, as the sealed act now says.
            self.timed = timed.clone();
            granted.rows().kept_in(&mut self.memory, agent);
            // The version the act carried is in force for every act after it, as the sealed act now says: the kinds the decision
            // carries is held once, settled so a project's declaration is a definition and a wall's move stays usable.
            match carried {
                Carries::Kinds(after) => self.memory.keep_kinds(after.settled())?,
                Carries::Nothing => {}
            }
            // The rows the act wrote are held now, so each unit it started or moved is counted in its nodes by the state they give.
            self.memory.count_act(content)?;
            if !content.keyings().is_empty() {
                // The keys the act made prove the acts after it, those of this batch included, from memory.
                self.keep_origin(self.memory.origin_keys(self.wall)?);
            }
        }
        Ok(())
    }
}
