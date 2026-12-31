//! The starting of a product wall's platform administration agent by the keeper (ADR 0017; founder, 2026-12-21: "then C").

use super::administrator::Administrator;
use super::seat::Seat;
use super::whole::Keeper;
use crate::{Front, Opened};
use action::operation::Operation;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::founding::Founder;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use contract::state::State;
use engine::command::{Command, NewGrant, Starting};
use engine::grant::{Clauses, Row, operations};
use engine::read::{Granted, Read};
use node::link::Named;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::{KeyRow, OriginKey};

/// What the grants of a wall's administration agent lack of those the wall's first agent was founded with.
#[derive(Debug)]
pub struct Lacking {
    /// The operations it holds no grant of over the whole wall.
    operations: Vec<Operation>,
    /// The grant nodes it holds within a clause: the grant of the same operation over the whole wall takes the place of each, as an act is
    /// held to the scope of the one grant it is decided under.
    narrower: Vec<Uuid>,
}

impl Front {
    /// What the administration agent `agent` lacks on the wall `opened` of every operation the founding grants the wall's first agent
    /// (`Founder::command`), each over the whole wall, from the wall's grant nodes as the engine reads them.
    ///
    /// # Errors
    /// The refusals of the read.
    async fn administration_lacks(&self, opened: &Opened, agent: Uuid) -> Result<Lacking, Refusal> {
        let granted = self.walls(&opened.environment).grants(&opened.writer).await?;
        let held: Vec<_> = granted.iter().filter(|grant| grant.holders().iter().any(|change| change.member().id() == agent && change.step().joins())).map(Granted::row).collect();
        let (whole, within): (Vec<_>, Vec<_>) = held.into_iter().partition(|row| *row.scope() == Clauses::open());
        Ok(Lacking {
            operations: operations().filter(|operation| !whole.iter().any(|row| row.operation() == *operation)).collect(),
            narrower: within.into_iter().map(Row::node).collect(),
        })
    }

    /// The administration agent's seat on the wall `opened`, when its key is begun there: read by its public half, by the store's own
    /// column.
    ///
    /// # Errors
    /// The refusals of the read.
    pub(crate) async fn administrator_seat(&self, opened: &Opened, administrator: &Administrator) -> Result<Option<Seat>, Refusal> {
        let public = administrator.public_bytes()?;
        let rows: Vec<KeyRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(public.to_vec()))).await?;
        Ok(rows.into_iter().next().map(|row| Seat { wall: opened.writer.wall(), ids: KeyIds::new(row.public().origin(), row.public().id(), row.public().agent()) }))
    }

    /// The administration agent `administrator` started on the wall `opened` by `keeper`, while the keeper's key stands: its start, as
    /// the wall's one administration agent, under the project's Agent kind; its grants, those of the wall's first agent, since a superuser
    /// does on a product's wall what its developer does (design.md section 8) and a restore begins the keeper's key as that first agent,
    /// which gives every grant it holds; and its key. Each step is found again by what the wall holds, so a call that stopped is finished
    /// by the same call and nothing is done twice: the agent's facts, its grants, its key row. An agent seated before it held these grants
    /// is given the ones it lacks by one act more, and leaves the narrower ones by another; the acts before them stay as they are. A wall the keeper did not found, which the
    /// developer founded with a key of their own, holds no seat of the keeper, and no administration agent is started on it
    /// (`Administered::Unkept`).
    ///
    /// # Errors
    /// `PlatformKeyMissing` when the agent's key row is not read back after its act; the refusals of the reads and of each act.
    pub(crate) async fn administered(&self, opened: &Opened, keeper: &Keeper, administrator: &Administrator) -> Result<Administered, Refusal> {
        let seated = self.administrator_seat(opened, administrator).await?;
        let lacking = self.administration_lacks(opened, administrator.agent()).await?;
        if let (Some(seat), true, true) = (&seated, lacking.operations.is_empty(), lacking.narrower.is_empty()) {
            return Ok(Administered::Seated(seat.clone()));
        }
        let Some(seat) = self.seat(opened, keeper).await? else { return Ok(Administered::Unkept) };
        let agent = Starting::of_version_as(&Founder::agent_kind(keeper.project())?, administrator.agent())?.stating(State::Active.stated()?);
        let started = !self.walls(&opened.environment).current_facts(&opened.writer, administrator.agent()).await?.is_empty();
        if !started {
            let command = keeper.signs(&seat, "starts the wall's platform administration agent")?.administered_by(agent.clone());
            let _started = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        if !lacking.operations.is_empty() {
            let mut command = keeper.signs(&seat, "grants the wall's platform administration agent every operation the wall's first agent holds")?;
            for operation in lacking.operations {
                command = command.creating_grant(&NewGrant::new(operation, &agent))?;
            }
            let _granted = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        // An act that creates a grant calls Grant alone, so the narrower grants are left in an act of their own, after the wider ones stand.
        if !lacking.narrower.is_empty() {
            let mut command = keeper.signs(&seat, "takes the wall's platform administration agent out of the narrower grants")?;
            for narrower in lacking.narrower {
                command = command.leaving(&agent, &Named::Node(narrower));
            }
            let _left = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        if let Some(seat) = seated {
            return Ok(Administered::Seated(seat));
        }
        let command = keeper.signs(&seat, "begins the key of the wall's platform administration agent")?.beginning_key(administrator.first_key()?);
        let _begun = Refusal::applied(&opened.writer.apply(command).await?)?;
        Ok(Administered::Seated(self.administrator_seat(opened, administrator).await?.ok_or(Refusal::PlatformKeyMissing)?))
    }
}

/// What a wall holds of its platform administration agent once `Front::administered` is done with it.
#[derive(Debug)]
pub enum Administered {
    /// The agent's key stands on the wall, at this seat.
    Seated(Seat),
    /// The wall holds no keeper, so no act of the keeper started an agent on it: the developer founded it with a key of their own.
    Unkept,
}

impl Keeper {
    /// A command the keeper signs at `seat`, for `reason`, carrying nothing yet.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed; the engine's of the command.
    pub(super) fn signs(&self, seat: &Seat, reason: &str) -> Result<Command, Refusal> {
        let key = OriginKey::new(|named| seat.ids.named(named), self.seed.as_slice())?;
        Ok(Command::new(seat.place().signer(key, id::issue())?, String::from(reason), Vec::new())?)
    }
}
