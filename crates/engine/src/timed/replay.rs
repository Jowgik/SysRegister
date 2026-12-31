//! The trigger kinds of a wall made again from its record (design.md section 9). A child of the trigger kinds, above the record and the
//! audit's hold; the trigger kinds themselves name neither, so a command can name a trigger kind with no link back to the record.

use super::Timed;
use super::refusal::Refusal;
use crate::command::{Declare, Sent};
use crate::kind_rules::carried::Carried;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::recorded::{Act, Entry, Unkept};
use crate::refusal::Refusal as EngineRefusal;
use crate::sealing::held::Hold;

impl Timed {
    /// The kinds of `wall` as its record holds them: the acts in the order of the wall's sequence, each applied move to a trigger
    /// kind's version putting it in force again at the time it had, each act a kind started counted for its kind. The record is the one
    /// source: a writer that starts again on a wall holds what the writer before it held. A kind whose move act the audit holds out
    /// (`hold`) is not in force: it starts nothing while held, and the writer reads the record again when the hold changes. What a
    /// held kind started before is still counted for its kind: it is in the record.
    ///
    /// # Errors
    /// The refusal of a stored command that cannot be read, `Fault::CommandMissing` for an act with no command stored that the audit
    /// does not hold out, `DeclaringDoorRetired` for an applied act of the retired door the audit does not hold out, or
    /// `FiringsBeyondCount`.
    pub(crate) fn replayed(wall: base::id::Uuid, acts: &[Act], hold: &Hold<'_>, held_kinds: &WallKinds) -> Result<Self, EngineRefusal> {
        let mut kinds = Self::empty(wall);
        for act in acts {
            let command = match act.sent() {
                Ok(sent) => match sent {
                    Sent::Made(command) => *command,
                    // A written act is read as the command its body says, parsed again with the ids it stored (`crate::body`), so what
                    // it declared is declared here as what a command made in Rust declares.
                    Sent::Written(unparsed) => unparsed.replayed(held_kinds)?,
                },
                Err(unkept) => {
                    // An act whose command is not stored or does not read is one the audit holds out by its transaction
                    // (`Why::CommandMissing`, `Why::CommandUnreadable`): it is read around, declaring nothing while held (design.md
                    // section 11). Any other is a record that lost what it declared, refused with its cause.
                    if let Entry::Act(header, _kept) = act.entry()
                        && hold.holds(header.id(), &[])
                    {
                        continue;
                    }
                    return Err(match unkept {
                        Unkept::Missing => crate::recorded::fault::Fault::CommandMissing.into(),
                        Unkept::Unreadable(refusal) => refusal,
                    });
                }
            };
            if let Entry::Act(header, _kept) = act.entry()
                && header.outcome() == transaction::outcome::Outcome::<crate::cause::Cause>::Applied
            {
                kinds = kinds.founded(command.content());
                // The old declaring door is retired (founder, 2026-12-17: "I don't see any reason to keep old door"): a record that
                // holds an act applied through it is refused here, by the code a new act through it is refused with, and nothing it
                // declared is put in force. An act the audit holds out declares nothing while held, as before.
                for declaration in command.content().declarations() {
                    match declaration {
                        Declare::Kind(_retired) if !hold.holds(header.id(), &[]) => return Err(KindRule::Firing(Refusal::DeclaringDoorRetired).into()),
                        Declare::Kind(_) | Declare::Fact(_) | Declare::Measure(_) => {}
                    }
                }
                // A wall's move to a trigger kind's version puts it in force again at the move's time, as the writer took it
                // (`moved_under`); a project's declaration of one is a definition only and puts nothing here. Read back as the load
                // reads every carried version (`Carried::stored`), from the act's own facts.
                let facts = command.content().action_facts();
                if Carried::marked(facts) && !hold.holds(header.id(), &[]) {
                    let restored = Carried::stored(wall, header.id(), facts.stated().filter(|fact| Carried::owns(fact.attribute())).map(|fact| (fact.attribute(), fact.value())))?;
                    if let Some(version) = restored.moved_trigger() {
                        kinds = kinds.moved(version, header.time())?;
                    }
                }
            }
            if let crate::command::Started::ByKind(initiated) = command.started() {
                kinds = kinds.fired(initiated.caused())?;
            }
        }
        Ok(kinds)
    }
}
