//! The webhook keys of a product's wall, begun by the wall's platform administration agent (ADR 0014; founder, 2026-12-22: "ok.").
//!
//! The kind is declared once, on the product's project wall, by that wall's administration agent, and each wall takes it by its own
//! move, signed by its own administration agent and carrying the project's sealed declaring act: a wall holds the kinds of its one
//! project and of no other (design.md 4.7). Then each key is one act: its unit started under the key's id, its seed drawn now and stated
//! as a sensitive fact the engine seals. Every step is found again by what the wall holds, so a call that stopped is finished by the next
//! one and nothing is done twice.

use super::administrator::Administrator;
use super::seat::Seat;
use super::whole::Keeper;
use crate::platform::{self, webhook_declarations, webhook_kind};
use crate::{Front, Opened};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::founding::Founder;
use contract::refusal::Refusal;
use contract::secret;
use contract::state::State;
use engine::cause::Cause;
use engine::command::{Command, Declare, DeclaringCommand, FactAsk, NewGrant, Starting};
use engine::grant::Clause;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::HeldKind;
use engine::kind_rules::refusal::Rule;
use engine::read::Read;
use engine::refusal::Refusal as EngineRefusal;
use engine::seeds::{WEBHOOK_KEY_KIND, WEBHOOK_KEY_SEED};
use record::fact::Stance;
use record::start::Start;
use std::collections::BTreeSet;
use store::record::start::StartColumn;
use store::stored::Cell;
use unit::records::Entity;
use unit::shelf::Version;

/// A wall's administration agent at its seat there.
#[derive(Debug)]
pub struct Acting {
    administrator: Administrator,
    seat: Seat,
}

/// Whether a wall holds the webhook key kind in force.
#[derive(Debug)]
pub enum Kinded {
    /// It holds the kind as this front knows it.
    Held,
    /// It holds no kind of the name.
    Unheld,
}

impl Front {
    /// Each of `keys` the wall `opened` holds no unit of, begun there by the wall's administration agent, one act for each: the one way a
    /// webhook key comes to be, for an endpoint added now and for one registered before its key was a fact of the wall. The product's
    /// standing is held across the acts, as every write's is (`Front::apply`), and one call at a time takes the kind and begins keys.
    ///
    /// # Errors
    /// `ReadUnadministered` for a wall of no product, or one no keeper of the front founded, which holds no administration agent;
    /// `ProductStopped` and `ProductNotActive`; the engine's `UnitOfNoKindInForce` for a project wall, which holds definitions and no
    /// units of them; `HeadUnknown` while the sealer has not signed the project's declaring act yet, and the same call finishes it
    /// afterwards; `KindUnknown` for a wall that holds another kind of the name; the refusals of the reads and of each act.
    pub(crate) async fn webhook_keys_begun(&self, opened: &Opened, keys: &BTreeSet<Uuid>) -> Result<(), Refusal> {
        let wall = opened.writer.wall();
        let product = self.product_of(wall).await?.ok_or(Refusal::ReadUnadministered)?;
        let _one_call = self.webhook_keys.lock().await;
        let standings = self.carried.read().await;
        platform::admit(&standings, wall)?;
        let missing = self.webhook_keys_missing(opened, keys).await?;
        if missing.is_empty() {
            return Ok(());
        }
        let keeper = self.keeper_of(product).await?.ok_or(Refusal::ReadUnadministered)?;
        if wall == keeper.project() {
            return Err(Refusal::Refused(Cause::Kind(Rule::UnitOfNoKindInForce)));
        }
        let kind = webhook_kind(keeper.project())?;
        let acting = self.webhook_acting(opened, &keeper).await?;
        self.webhook_kind_taken(opened, &keeper, &acting, &kind).await?;
        for key in missing {
            let seed = secret::drawn()?;
            let unit = Starting::of_version_as(&kind, key)?
                .stating(State::Active.stated()?)
                .stating(FactAsk::new(WEBHOOK_KEY_SEED, FactValue::bytes(seed.as_slice())?, Stance::Assert));
            let command = acting.administrator.signs(&acting.seat, "begins a webhook key, its seed sealed by the key service")?.starting(unit);
            let _begun = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        Ok(())
    }

    /// Those of `keys` the wall `opened` holds no unit of, by one read of their starts.
    async fn webhook_keys_missing(&self, opened: &Opened, keys: &BTreeSet<Uuid>) -> Result<BTreeSet<Uuid>, Refusal> {
        let asked = Read::<Start<Marked>>::of()?.among(StartColumn::Unit, keys.iter().map(|key| Cell::Id(*key)).collect());
        let held: Vec<Start<Marked>> = self.walls(&opened.environment).select(&opened.writer, &asked).await?;
        let begun: BTreeSet<Uuid> = held.iter().map(Start::unit).collect();
        Ok(keys.difference(&begun).copied().collect())
    }

    /// The administration agent of the wall `opened` at its seat, holding the two grants a webhook key needs, given by `keeper` when it
    /// holds them not: to declare, and to start units of the webhook key kind and of no other.
    async fn webhook_acting(&self, opened: &Opened, keeper: &Keeper) -> Result<Acting, Refusal> {
        let administrator = self.administrator_of(opened.writer.wall()).await?.ok_or(Refusal::ReadUnadministered)?;
        let seat = self.administrator_seat(opened, &administrator).await?.ok_or(Refusal::ReadUnadministered)?;
        let held = self.operations_held(opened, administrator.agent()).await?;
        let agent = Starting::of_version_as(&Founder::agent_kind(keeper.project())?, administrator.agent())?;
        let wanted = [
            (Operation::Declare, NewGrant::new(Operation::Declare, &agent)),
            (Operation::Start, NewGrant::new(Operation::Start, &agent).within(Clause::Kind(String::from(WEBHOOK_KEY_KIND)))),
        ];
        let lacking: Vec<NewGrant> = wanted.into_iter().filter(|(operation, _grant)| !held.contains(&operation.number())).map(|(_operation, grant)| grant).collect();
        if !lacking.is_empty() {
            let keeping = self.seat(opened, keeper).await?.ok_or(Refusal::ReadUnadministered)?;
            let mut command = keeper.signs(&keeping, "grants the wall's platform administration agent its webhook keys")?;
            for grant in &lacking {
                command = command.creating_grant(grant)?;
            }
            let _granted = Refusal::applied(&opened.writer.apply(command).await?)?;
        }
        Ok(Acting { administrator, seat })
    }

    /// The wall `opened` holding `kind`, by its own move, once the project's wall holds the declaration of it.
    async fn webhook_kind_taken(&self, opened: &Opened, keeper: &Keeper, acting: &Acting, kind: &Version<Entity>) -> Result<(), Refusal> {
        match self.webhook_kinded(opened, kind).await? {
            Kinded::Held => return Ok(()),
            Kinded::Unheld => {}
        }
        let project = self.opened(keeper.project()).await?;
        match self.webhook_kinded(&project, kind).await? {
            Kinded::Held => {}
            Kinded::Unheld => {
                let declaring = self.webhook_acting(&project, keeper).await?;
                self.webhook_facts_declared(&project, &declaring).await?;
                let carried = Carried::declared(keeper.project(), kind, &webhook_declarations()?).map_err(EngineRefusal::Carry)?;
                Self::webhook_carried(&project, &declaring, "declares the webhook key kind", &carried).await?;
            }
        }
        // The project's act is carried as its wall sealed it, so this is refused `HeadUnknown` until the sealer has signed it.
        let declared = self.declaring_kind(keeper.project(), WEBHOOK_KEY_KIND).await?;
        self.webhook_facts_declared(opened, acting).await?;
        let carried = Carried::moved(keeper.project(), kind, declared, &webhook_declarations()?).map_err(EngineRefusal::Carry)?;
        Self::webhook_carried(opened, acting, "moves to the webhook key kind", &carried).await
    }

    /// Whether the wall `opened` holds `kind`.
    ///
    /// # Errors
    /// `KindUnknown` when it holds another version or another body under the name.
    async fn webhook_kinded(&self, opened: &Opened, kind: &Version<Entity>) -> Result<Kinded, Refusal> {
        let kinds = self.carriages(opened).await?.in_force(opened.writer.wall())?;
        match kinds.in_force(kind.name()) {
            None => Ok(Kinded::Unheld),
            Some(held) if held.class() == kind.class() && held.version() == kind.version() && held.encoded() == kind.encoded() => Ok(Kinded::Held),
            Some(_another) => Err(Refusal::KindUnknown),
        }
    }

    /// The attributes the kind states declared on the wall `opened`, those it does not hold, in one act of its administration agent.
    async fn webhook_facts_declared(&self, opened: &Opened, acting: &Acting) -> Result<(), Refusal> {
        let standing = self.standing(opened).await?;
        let missing: Vec<_> = webhook_declarations()?.into_iter().filter(|each| !standing.contains_key(&each.attribute())).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let mut declaring = DeclaringCommand::new(acting.administrator.signer(&acting.seat)?, String::from("declares what the webhook key kind states"))?;
        for each in missing {
            declaring = declaring.declaring(Declare::Fact(each));
        }
        let _declared = Refusal::applied(&opened.writer.apply(Command::from(declaring)).await?)?;
        Ok(())
    }

    /// The version `carried` carried by an act of the wall `opened`, signed by its administration agent for `reason`.
    async fn webhook_carried(opened: &Opened, acting: &Acting, reason: &str, carried: &Carried) -> Result<(), Refusal> {
        let mut command = acting.administrator.signs(&acting.seat, reason)?;
        for fact in carried.facts()? {
            command = command.action_stating(fact);
        }
        let _carried = Refusal::applied(&opened.writer.apply(command).await?)?;
        Ok(())
    }
}
