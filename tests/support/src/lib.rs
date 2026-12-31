//! The project's declaring act as its wall sealed it, made once for every test that moves a wall to a kind version (design.md 4.7:
//! "Each wall takes a version by its own sealed move act, which holds the whole version, so each wall verifies alone"; founder,
//! 2026-11-20, "build b": a move carries the project's sealed declaring act). The project's wall has applied the declaring act
//! through its writer; here the action is read back through the engine's typed read, the block that sealed it is taken from the
//! wall's stored chain once the chain holds together, the sealer signs the block's head with the key the wall's writer is given, and
//! the inclusion proof is made over the leaves the commit wrote in the actions table. No row and no seal is made by hand.

use crate::failure::Failure;
use action::Row as ActionRow;
use action::fact::Row as ActionFactRow;
use base::id::Uuid;
use base::mark::Read as Marked;
use engine::kind_rules::declaring::Declaring;
use engine::read::Read;
use engine::sealing::BlockRow;
use engine::walls::Walls;
use engine::writer::Writer;
use seal::head::Head;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::tree::Tree;
use seal::verify::Verdict;
use sealer::signing::Sealer;
use std::io::Write as _;
use store::stored::Reads;

pub mod database;
pub mod failure;
pub mod plan;
pub mod project;
pub mod row;

/// One line a test says of what it measured, written to the standard output.
///
/// # Errors
/// The standard output takes no line.
pub fn said(line: std::fmt::Arguments<'_>) -> Result<(), std::io::Error> {
    writeln!(std::io::stdout().lock(), "{line}")
}

/// One line a test says beside its output, written to the standard error.
///
/// # Errors
/// The standard error takes no line.
pub fn noted(line: std::fmt::Arguments<'_>) -> Result<(), std::io::Error> {
    writeln!(std::io::stderr().lock(), "{line}")
}

/// Says one line through `said`; a line the output does not take ends the test with its own cause.
#[macro_export]
macro_rules! say {
    ($($line:tt)*) => { $crate::said(format_args!($($line)*))? };
}

/// Says one line through `noted`; a line the output does not take ends the test with its own cause.
#[macro_export]
macro_rules! note {
    ($($line:tt)*) => { $crate::noted(format_args!($($line)*))? };
}

/// What the front's binary needs to read its anchor beyond the run's own environment (`HEAD_STORE_BUCKET` and
/// `HEAD_STORE_CA_FILE`, as `scripts/green.sh` names them): the retention in days, the file `path`, written here with the
/// public key of a sealer of a drawn seed, and the credential file beside it, written from this process's own `AWS_*` names,
/// the `MinIO` credential the box gives the test. The host program writes the same file for a product; a test that lacks a
/// required name is refused here rather than given a value of its own.
///
/// # Errors
/// The seed is not 32 bytes, a required `AWS_*` name is unset or empty, one of them is not text, or a file cannot be written.
pub fn head_store(path: &std::path::Path) -> Result<[(&'static str, std::ffi::OsString); 3], Failure> {
    let seed: [u8; 32] = [base::id::issue().as_bytes().as_slice(), base::id::issue().as_bytes().as_slice()]
        .concat()
        .try_into()
        .map_err(|drawn: Vec<u8>| Failure::unequal("the count of the seed's bytes", &32_usize,&drawn.len()))?;
    // The public key only: this sealer never signs, so any wall does.
    std::fs::write(path, Sealer::for_wall(Uuid::nil(), seed).key().to_bytes()).map_err(|failed| Failure::file(path, failed))?;
    let credential = path.with_extension("credential");
    let mut text = String::new();
    for name in ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"] {
        let value = std::env::var(name).map_err(|why| Failure::variable(name, why))?;
        if value.is_empty() {
            return Err(Failure::missing("value of the test's variable", name));
        }
        text.push_str(name);
        text.push('=');
        text.push_str(&value);
        text.push('\n');
    }
    for name in ["AWS_SESSION_TOKEN", "AWS_ENDPOINT_URL"] {
        match std::env::var(name) {
            Ok(value) if value.is_empty() => {}
            Ok(value) => {
                text.push_str(name);
                text.push('=');
                text.push_str(&value);
                text.push('\n');
            }
            // Neither name is required: a run whose credential has no session and whose store has no endpoint of its own sets none.
            Err(std::env::VarError::NotPresent) => {}
            Err(why @ std::env::VarError::NotUnicode(_)) => return Err(Failure::variable(name, why)),
        }
    }
    std::fs::write(&credential, text).map_err(|failed| Failure::file(&credential, failed))?;
    Ok([
        ("HEAD_STORE_RETENTION_DAYS", "1".into()),
        ("HEAD_STORE_SEALER_KEY_FILE", path.as_os_str().to_owned()),
        ("HEAD_STORE_CREDENTIAL_FILE", credential.as_os_str().to_owned()),
    ])
}

/// What a check asks of the nets of a transaction's paths: the nets of one unit, read from `Nets::measured`, the one walk of
/// them.
pub trait NetsOf {
    /// The (measure, net) of `unit` that are not zero, in measure order.
    fn of_unit(&self, unit: Uuid) -> Vec<(Uuid, i128)>;
}

impl NetsOf for record::path::Nets {
    fn of_unit(&self, unit: Uuid) -> Vec<(Uuid, i128)> {
        self.measured().filter(|(held, _measure, _net)| *held == unit).map(|(_held, measure, net)| (measure, net)).collect()
    }
}

/// What a check asks of a claim: the claim as it arrives with the proof `signature` of the key `key`, made through the one door
/// of a delivered claim (`Received::restored`) from the claim's own ids, payload and custom key.
pub trait Receives {
    /// The claim with its proof, not yet proven.
    ///
    /// # Errors
    /// The door's refusal: `ProofNotSixtyFourBytes`, or the claim's own refusal of its custom key.
    fn received(self, key: Uuid, signature: &[u8]) -> Result<trigger::claim::Received, trigger::refusal::Refusal>;
}

impl Receives for trigger::claim::Claim {
    fn received(self, key: Uuid, signature: &[u8]) -> Result<trigger::claim::Received, trigger::refusal::Refusal> {
        let named = |name: trigger::claim::Named| match name {
            trigger::claim::Named::Wall => self.wall(),
            trigger::claim::Named::Id => self.id(),
            trigger::claim::Named::Agent => self.agent(),
            trigger::claim::Named::Action => self.action(),
        };
        trigger::claim::Received::restored(self.origin(), named, self.payload(), self.custom().clone(), key, signature)
    }
}

/// What a check asks of a trigger: the cause of a kind that started it, read from its source, the one record of who started it.
pub trait CausedBy {
    /// The cause, or none for a trigger an origin's key signed.
    fn caused_by(&self) -> Option<&trigger::source::Caused>;
}

impl CausedBy for trigger::Proven {
    fn caused_by(&self) -> Option<&trigger::source::Caused> {
        match self.source() {
            trigger::source::Source::Caused(caused) => Some(caused),
            trigger::source::Source::Signed(_proof) => None,
        }
    }
}

impl<M> CausedBy for trigger::Trigger<M> {
    fn caused_by(&self) -> Option<&trigger::source::Caused> {
        match self.source() {
            trigger::source::Source::Caused(caused) => Some(caused),
            trigger::source::Source::Signed(_proof) => None,
        }
    }
}

/// What a check asks of a command: the kind's start it carries when the writer started its trigger for a kind, read from
/// `Command::started`, the one reading of who started it.
pub trait StartedBy {
    /// The kind's start, or none for a trigger an origin signed.
    fn initiated(&self) -> Option<&engine::command::Initiated>;
}

impl StartedBy for engine::command::Command {
    fn initiated(&self) -> Option<&engine::command::Initiated> {
        match self.started() {
            engine::command::Started::ByKind(initiated) => Some(initiated),
            engine::command::Started::ByOrigin => None,
        }
    }
}

async fn rows<S: Reads>(walls: &Walls, by: &Writer) -> Result<Vec<S>, Failure>
where
    engine::refusal::Refusal: From<S::Refusal>,
{
    Ok(walls.select::<S>(by, &Read::<S>::of()?).await?)
}

/// The declaring act of the project's wall that `project` serves, applied as the transaction `declared`: its action as the wall
/// stored it, the block that sealed it, the proof of its leaf among the leaves the commit wrote and `sealer`'s signature of the
/// block's head. `sealer` is the sealer whose key the wall's writer is given as its anchor.
///
/// # Errors
/// A read's refusal; no action or no block of the transaction; a chain that does not hold together.
pub async fn declared_by(walls: &Walls, project: &Writer, declared: Uuid, sealer: &Sealer) -> Result<Declaring, Failure> {
    let wall = project.wall();
    let held: Vec<ActionRow<Marked>> = rows(walls, project).await?;
    let written: Vec<ActionRow<Marked>> = held.into_iter().filter(|row| row.transaction() == declared).collect();
    let row = written.first().ok_or_else(|| Failure::missing("action the transaction of this wall wrote", &(declared, wall)))?.clone();
    let facts: Vec<ActionFactRow<'static, Marked>> = rows(walls, project).await?;
    let own = facts.into_iter().filter(|fact| fact.action() == row.id()).map(ActionFactRow::into_fact).collect();
    let action = row.assemble(own)?;
    let leaves = Leaves::parse(written.iter().map(ActionRow::leaf).collect())?;
    let index = written.iter().position(|each| each.leaf() == action.leaf()).ok_or_else(|| Failure::missing("leaf of the action among the commit's", &written))?;
    let proof = Tree::build(&leaves)?.proof(index)?;

    let blocks: Vec<BlockRow<Marked>> = rows(walls, project).await?;
    let sequence = blocks
        .iter()
        .find(|block| block.sealed() == engine::sealing::Sealed::Act(declared))
        .ok_or_else(|| Failure::missing("block of this wall that seals the transaction", &(wall, declared)))?
        .sequence();
    let chain = walls.stored_chain(project).await?;
    let Verdict::Intact(intact) = chain.intact(&Publication::Nothing)? else {
        return Err(Failure::missing("chain that holds together on this wall", &wall));
    };
    let block = intact.block(sequence).ok_or_else(|| Failure::missing("block of this sequence in the wall's chain", &(wall, sequence)))?;
    let signature = sealer.sign(&Head::of(block))?.signature();
    Ok(Declaring::of(&action, block.clone().stored(), proof, signature))
}
