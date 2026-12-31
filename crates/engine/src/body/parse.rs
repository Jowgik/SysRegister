//! The translation of a body to the command it says.

use crate::body::action_facts::{asked, updated};
use crate::body::call::CalledBody;
use crate::body::change::TargetBody;
use crate::body::declare::DeclareBody;
use crate::body::erasure::ErasureBody;
use crate::body::ids::Ids;
use crate::body::kind::UnderBody;
use crate::body::kind_declared::KindDeclaredBody;
use crate::body::kind_end::KindEndBody;
use crate::body::refusal::Refusal;
use crate::body::start::StartBody;
use crate::body::transfer::TransferBody;
use crate::body::whole::Body;
use crate::command::changing::Changing;
use crate::command::declare::Declare;
use crate::command::origination::Origination;
use crate::command::reading::Reading;
use crate::command::starting::Starting;
use crate::command::unparsed::Unparsed;
use crate::command::whole::Command;
use crate::command::written::Written;
use crate::declaration::fact::FactDeclaration;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::refusal::Refusal as EngineRefusal;
use base::fact::FactValue;
use base::id::{self, Uuid};
use node::fact::Ask;
use node::link::{Beginning, Named};
use node::member::Member;
use trigger::key::{KeyMeta, KeyNamed, PublicKey};
use trigger::refusal::Refusal as TriggerRefusal;

/// The command a written trigger's body says, with the ids its parse issued recorded in its origination: the one translation of a body,
/// made in the writer's turn under the kinds the wall holds then (`Command::parsed`) and again, with the stored ids, by a replay.
///
/// # Errors
/// `NotJson` or `ShapeWrong` for a body that is no body; the refusal of the part a body's content breaks, whole, with its own code (an
/// id the abstract unit refuses, a reason, a move, a fact's value, a start of a kind the wall does not hold, a call's pin); a replay's
/// `IdsExhausted` or `IdsLeft`.
pub(super) fn parse(written: &Unparsed, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
    parse_with(written, kinds, false)
}

/// The command a historical stored body says, parsed again with its stored ids: erasures written before confirmations were required
/// replay as the erasures they were, while today's live parse still refuses a body without confirmations.
pub(super) fn parse_replayed(written: &Unparsed, kinds: &WallKinds) -> Result<Command, EngineRefusal> {
    parse_with(written, kinds, true)
}

fn parse_with(written: &Unparsed, kinds: &WallKinds, replayed: bool) -> Result<Command, EngineRefusal> {
    let body: Body = serde_json::from_slice(written.body()).map_err(|error| Refusal::of(&error))?;
    let wall = written.received().claim().wall();
    // An act that declares does nothing else (JG064, which `DeclaringCommand` holds by its type for a command made in Rust): a body that
    // names a declaration and any other part is refused whole, so no fact of the act can use a declaration the act is making.
    let declares = !body.declarations.is_empty() || !body.kinds_declared.is_empty() || body.kind_end.is_some();
    let erases = body.erasures.as_ref().is_some_and(|erasures| !erasures.is_empty());
    let acts = erases || !(body.transfers.is_empty() && body.starts.is_empty() && body.changes.is_empty() && body.joins.is_empty() && body.leaves.is_empty() && body.nodes_begun.is_empty() && body.keys_begun.is_empty() && body.keys_ended.is_empty());
    let calls = match body.call {
        CalledBody::Nothing => false,
        CalledBody::Kind(_) => true,
    };
    if declares && (acts || calls) {
        return Err(Refusal::DeclaresAndActs.into());
    }
    let mut ids = Ids::of(written.issued());
    let transaction = ids.next()?;
    let moves = body.transfers.iter().map(TransferBody::declared).collect::<Result<Vec<_>, _>>()?;
    // The origination the parse builds under holds no id yet: the ids are known when the parse is over, and the command is given the
    // origination that records them as the parse's last step.
    let mut command = Command::restored(Origination::Written(Box::new(Written::parsed(written.received().clone(), written.body().to_vec(), Vec::new()).with_stored(written.stored().cloned()))), transaction, Vec::new(), body.reason, moves)?;
    for fact in &body.trigger_facts {
        command = command.trigger_stating(fact.ask()?);
    }
    command = match &body.trigger_under {
        UnderBody::Generic => command,
        UnderBody::Kind(kind) => command.trigger_under(&kind.name, kind.version)?,
    };
    for fact in asked(&body.action_facts)? {
        command = command.action_stating(fact);
    }
    for fact in &body.transaction_facts {
        command = command.transaction_stating(fact.ask()?);
    }
    command = match &body.transaction_under {
        UnderBody::Generic => command,
        UnderBody::Kind(kind) => command.transaction_under(&kind.name, kind.version)?,
    };
    // The units each start names for its links, kept with the start's unit: the nodes they expand to are begun after the nodes the body
    // begins, so each node's position, and with it its id, is fixed by the body (`Beginning::derived`).
    let mut linking: Vec<(Uuid, &StartBody)> = Vec::new();
    for start in &body.starts {
        let unit = ids.next()?;
        let mut starting: Starting = kinds.startable(&start.kind, start.version, unit)?;
        for fact in &start.facts {
            starting = starting.stating(fact.ask()?);
        }
        command = command.starting(starting);
        linking.push((unit, start));
    }
    for change in &body.changes {
        let mut changing = match &change.target {
            TargetBody::Unit(unit) => Changing::new(id::parse(unit)?),
            TargetBody::Node(node) => Changing::node(id::parse(node)?),
        };
        for fact in &change.facts {
            changing = changing.stating(fact.ask()?);
        }
        command = command.changing(changing);
    }
    for (position, begun) in body.nodes_begun.iter().enumerate() {
        command = command.beginning(begun.beginning(wall, transaction, position)?);
    }
    command = linked(command, &linking, kinds, wall, transaction)?;
    command = declaring(command, &body.declarations, &body.kinds_declared, body.kind_end.as_ref(), wall)?;
    for read in &body.reads {
        command = command.restored_reading(Reading::restored(wall, id::parse(&read.unit)?, read.version));
    }
    for join in &body.joins {
        command = command.joining(&join.member.named()?, &Named::node(&join.node)?);
    }
    for leave in &body.leaves {
        command = command.leaving(&leave.member.named()?, &Named::node(&leave.node)?);
    }
    let origin = written.received().claim().origin();
    let ordered_by = written.received().claim().agent();
    command = keys_begun(command, &body.keys_begun, &mut ids, origin, ordered_by)?;
    for ended in &body.keys_ended {
        command = command.ending_key(id::parse(ended)?);
    }
    command = match &body.call {
        CalledBody::Nothing => command,
        CalledBody::Kind(call) => command.calling_giving(&call.name, call.version, call.grant.operation(), call.given()?).map_err(Rule::Unit)?,
    };
    // A body of a contract before 15 names no list: its command has none, and stores and hashes as it did (ADR 0012 step 2).
    command = command.restored_erasing(ErasureBody::listed(body.erasures.as_deref(), replayed)?);
    let issued = ids.finished()?;
    let command = command.originated(Origination::Written(Box::new(Written::parsed(written.received().clone(), written.body().to_vec(), issued).with_stored(written.stored().cloned()))));
    Ok(match written.stored() {
        Some(stored) => command.with_stored(stored.clone()),
        None => command,
    })
}

/// `command` beginning each key of `keys`, with its metadata when the body names all four fields.
///
/// # Errors
/// The refusal of a key's id, public bytes or metadata fields.
fn keys_begun(mut command: Command, keys: &[crate::body::KeyBody], ids: &mut Ids, origin: Uuid, ordered_by: Uuid) -> Result<Command, EngineRefusal> {
    for key in keys {
        let (agent, key_id) = (id::parse(&key.agent)?, ids.next()?);
        let public = PublicKey::parse(
            |name| match name {
                KeyNamed::Origin => origin,
                KeyNamed::Id => key_id,
                KeyNamed::Agent => agent,
            },
            &key.public,
        )?;
        let meta = match (&key.name, &key.reason, &key.tag, &key.role) {
            (None, None, None, None) => None,
            (name, reason, tag, role) => {
                let name = name.as_deref().ok_or(TriggerRefusal::KeyNameMissing)?;
                let reason = reason.as_deref().ok_or(TriggerRefusal::KeyReasonMissing)?;
                let tag = tag.as_deref().ok_or(TriggerRefusal::KeyTagMissing)?;
                let role = role.as_deref().ok_or(TriggerRefusal::KeyRoleMissing)?;
                Some(KeyMeta::new(ordered_by, name, reason, tag, role)?)
            }
        };
        command = match meta {
            Some(meta) => command.beginning_key_named(public, meta),
            None => command.beginning_key(public),
        };
    }
    Ok(command)
}

/// `command` beginning the nodes the links of each start of `linking` expand to.
///
/// # Errors
/// The refusal of a link the kind does not take (`StartBody::expansion`), of a state's text or of a node.
fn linked(mut command: Command, linking: &[(Uuid, &StartBody)], kinds: &WallKinds, wall: Uuid, transaction: Uuid) -> Result<Command, EngineRefusal> {
    for (unit, start) in linking {
        for link in start.expansion(kinds)? {
            // The node's position is how many nodes the command begins already: those of the body, then each one expanded.
            let position = command.content().links().begun().len();
            let state = Ask::Fact { attribute: link.state, value: FactValue::text(&link.begins)? };
            let node = Beginning::restored(wall, transaction, position, Member::Record(*unit), &[Member::Record(link.target)], vec![state], link.under)?;
            command = command.expanding(node, link.target, &link.kind);
        }
    }
    Ok(command)
}

/// `command` declaring the facts and measures of `declarations`, and stating the facts that carry each kind of `kinds_declared`, read
/// against the facts declared beside it, and those of the step `kind_end` of a kind's end, when the body takes one.
///
/// # Errors
/// The refusal of a declaration, a measure's id or a kind version, with its own code; the abstract unit's of a step's name or time.
fn declaring(mut command: Command, declarations: &[DeclareBody], kinds_declared: &[KindDeclaredBody], kind_end: Option<&KindEndBody>, wall: Uuid) -> Result<Command, EngineRefusal> {
    let mut declared = Vec::with_capacity(declarations.len());
    let mut standing: Vec<FactDeclaration> = Vec::new();
    for each in declarations {
        match each {
            DeclareBody::Fact(fact) => {
                let declaration = fact.declaration()?;
                standing.push(declaration.clone());
                declared.push(Declare::Fact(declaration));
            }
            DeclareBody::Measure(measure) => declared.push(Declare::Measure(id::parse(measure)?)),
        }
    }
    command = command.restored_declaring(declared, Vec::new());
    for fact in updated(kinds_declared, kind_end, &standing, wall)? {
        command = command.action_stating(fact);
    }
    Ok(command)
}
