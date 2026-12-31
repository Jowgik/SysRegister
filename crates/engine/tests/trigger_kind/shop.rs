//! The shop scenarios of the firing (founder, 2026-11-19: "yes. build it and run the bars. but is it not what node does?"): the
//! wall's automation agent acts on a unit only when the unit's owner has given it authority, by the rule the individual wall holds
//! for every agent (plan.rs `yours`, `Memory::acts_for`): the owner puts its units in a pool node, the pool in an authority node,
//! and the agent into the authority node; taking the agent out revokes it. No new mechanism and no exemption for the automation
//! agent. A firing here states a fact on a unit, so it is a restating of a unit; a firing that only raises a unit by a path (the
//! "paying in" scenario) needs a firing that moves value, which the firing does not make (open.md, "Not built"). Each check is
//! named by its bar and its comment names the scenario.

use support::CausedBy as _;
use crate::shared::{applied, fired, headers, ok, receipts, run, stocked, triggers, Automated, Lane, Sara, World, STAMP};
use action::operation::Operation;
use base::id::Uuid;
use engine::command::Starting;
use engine::recorded::Record;
use engine::writer::{Clock, Writer};
use node::link::Beginning;
use support::failure::Failure;
use transaction::outcome::Outcome as Written;
use trigger::source::By;
pub(crate) use fixture::shared::{FAR, SECOND, not_yours, order, plus};

/// What the scenarios share: the owner's wall, whose first agent has begun its pool and an authority node that holds the pool and no
/// agent, and `count` orders of the owner in the pool.
pub(crate) struct Shop {
    pub(crate) lane: Lane,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) pool: Beginning,
    pub(crate) authority: Beginning,
    pub(crate) orders: Vec<Starting>,
}

/// A shop on a lane of its own, the automation agent granted State by the founding act and given no authority yet.
pub(crate) async fn shop(count: usize) -> Result<Shop, Failure> {
    let lane = crate::shared::lane().await?;
    shop_on(lane, count).await
}

pub(crate) async fn shop_on(lane: Lane, count: usize) -> Result<Shop, Failure> {
    let (world, writer) = crate::shared::founded_on(&lane, Clock::Hand, Automated::Granting(vec![Operation::State])).await?;
    let make = |reason: &str| world.command(reason, Vec::new());
    let (_seed, pool, authority, commands) = world.pool_and_authority(&make)?;
    for command in commands {
        ok(writer.apply(command).await, "the owner's pool and authority node")?;
    }
    ok(writer.apply(world.activates_automation()?).await, "the automation agent active")?;
    let orders = stocked(&world, &writer, &pool, count).await?;
    Ok(Shop { lane, world, writer, pool, authority, orders })
}

impl Shop {
    /// The owner gives the automation agent authority.
    pub(crate) async fn gives(&self) -> Result<(), Failure> {
        let make = |reason: &str| self.world.command(reason, Vec::new());
        ok(self.writer.apply(World::lets(&make, &self.authority, &self.world.automation_unit()?)?).await, "the owner gives authority")
    }

    /// The owner takes the automation agent out of the authority node.
    async fn takes_back(&self) -> Result<(), Failure> {
        let make = |reason: &str| self.world.command(reason, Vec::new());
        ok(self.writer.apply(World::withdraws(&make, &self.authority, &self.world.automation_unit()?)?).await, "the owner takes the authority back")
    }

    /// The kind "receipt" that reacts to the changes of orders.
    pub(crate) async fn follows(&self) -> Result<(), Failure> {
        ok(self.writer.apply(self.world.declares(self.world.reacting("receipt", STAMP, 1)?).await?).await, "declares the reacting kind")
    }

    /// How many acts of the wall are refused by the individual wall.
    pub(crate) async fn refused(&self) -> Result<usize, Failure> {
        Ok(headers(&self.lane.walls, &self.writer).await?.iter().filter(|header| header.outcome() == Written::Refused(not_yours())).count())
    }
}

/// The time of the writer's clock now: the time of an act of the owner.
pub(crate) async fn now(shop: &Shop, unit: Uuid) -> Result<i64, Failure> {
    Ok(applied(shop.writer.apply(shop.world.lapses(unit, FAR)?).await, "the owner states a time far away")?.time())
}

/// Wait until the wall holds at least `total` firings (at most thirty seconds).
pub(crate) async fn wait_for(shop: &Shop, total: usize) -> Result<(), Failure> {
    for _each in 0_i32..300_i32 {
        if fired(&shop.lane.walls, &shop.writer).await?.len() >= total {
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    Err(Failure::missing("this many firings in thirty seconds", &total))
}

// Scenario 1, salary: a scheduled firing restates the owner's unit (the cash drawer). It is refused UnitNotYours without the owner's
// authority, and applies after the owner gives it.
#[test]
fn enforced_salary_a_scheduled_firing_on_the_owners_unit_is_refused_without_authority_and_applies_after_the_owner_gives_it() -> Result<(), Failure> {
    run(async {
        let shop = shop(2).await?;
        let first = plus(now(&shop, order(&shop.orders, 0)?).await?, SECOND)?;
        ok(shop.writer.apply(shop.world.lapses(order(&shop.orders, 0)?, first)?).await, "the drawer states when it is due")?;
        ok(shop.writer.apply(shop.world.declares(shop.world.expiring("salary", STAMP, 1)?).await?).await, "declares the salary kind")?;
        wait_for(&shop, 1).await?;
        let before = (shop.refused().await?, receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 0)?).await?);
        shop.gives().await?;
        let later = plus(now(&shop, order(&shop.orders, 1)?).await?, SECOND)?;
        ok(shop.writer.apply(shop.world.lapses(order(&shop.orders, 1)?, later)?).await, "the second drawer states when it is due")?;
        wait_for(&shop, 2).await?;
        let after = receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 1)?).await?;
        if before == (1, Vec::new()) && after == [1] { Ok(()) } else { Err(Failure::unequal("the refusals and receipts without authority, and the receipts after the owner gave it", "(1, []) and [1]", &(before, after))) }
    })
}

// Scenario 2, revoke: the owner takes the automation agent out of the authority node. The next firing is refused; every earlier firing
// stays applied and names its agent.
#[test]
fn enforced_revoke_the_firing_after_the_owner_takes_the_agent_out_is_refused_and_the_earlier_one_stays_applied_and_names_its_agent() -> Result<(), Failure> {
    run(async {
        let shop = shop(2).await?;
        shop.gives().await?;
        shop.follows().await?;
        ok(shop.writer.apply(shop.world.pays(order(&shop.orders, 0)?)?).await, "the owner is paid on the first order")?;
        shop.takes_back().await?;
        ok(shop.writer.apply(shop.world.pays(order(&shop.orders, 1)?)?).await, "the owner is paid on the second order")?;
        let firings = fired(&shop.lane.walls, &shop.writer).await?;
        let agents: Vec<Uuid> = firings.iter().map(trigger::Trigger::agent).collect();
        let kept = receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 0)?).await?;
        let refused = receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 1)?).await?;
        if firings.len() == 2 && agents == [shop.world.automation()?; 2] && kept == [1] && refused.is_empty() && shop.refused().await? == 1 {
            Ok(())
        } else {
            Err(Failure::unequal("the agents of the firings, the receipts of each order and the refusals of the individual wall", &([shop.world.automation()?; 2], [1_i32], "none", 1_i32), &(agents, kept, refused, shop.refused().await?)))
        }
    })
}

// Scenario 4, receipt: a reacting firing that states a fact on the owner's order needs the owner's authority. Atomic: the payment that
// caused the refused firing is kept.
#[test]
fn atomic_receipt_a_refused_reacting_firing_does_not_undo_the_payment_that_caused_it() -> Result<(), Failure> {
    run(async {
        let shop = shop(1).await?;
        shop.follows().await?;
        let paid = applied(shop.writer.apply(shop.world.pays(order(&shop.orders, 0)?)?).await, "the owner is paid")?;
        let firings = fired(&shop.lane.walls, &shop.writer).await?;
        let receipt = receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 0)?).await?;
        let headers = headers(&shop.lane.walls, &shop.writer).await?;
        let kept = headers.iter().any(|header| header.id() == paid.transaction() && matches!(header.outcome(), Written::Applied));
        if kept && firings.len() == 1 && receipt.is_empty() && shop.refused().await? == 1 { Ok(()) } else { Err(Failure::unequal("that the payment is kept, the firings, the receipts and the refusals", &(true, 1_i32, "none", 1_i32), &(kept, firings.len(), receipt, shop.refused().await?))) }
    })
}

// Scenario 4, receipt: the refusal names the automation agent, the kind and the act that caused it, and says UnitNotYours.
#[test]
fn audited_receipt_the_refused_firing_names_the_automation_agent_the_kind_and_the_payment_and_why() -> Result<(), Failure> {
    run(async {
        let shop = shop(1).await?;
        shop.follows().await?;
        let paid = applied(shop.writer.apply(shop.world.pays(order(&shop.orders, 0)?)?).await, "the owner is paid")?;
        let firings = fired(&shop.lane.walls, &shop.writer).await?;
        let [one] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let header = headers(&shop.lane.walls, &shop.writer).await?.into_iter().find(|header| header.trigger() == one.id()).ok_or_else(|| Failure::missing("transaction of the firing", &one.id()))?;
        let caused = one.caused_by().ok_or_else(|| Failure::missing("cause of the firing", &one.id()))?;
        let names = one.agent() == shop.world.automation()? && caused.kind() == "receipt" && caused.by() == By::ActOn { act: paid.transaction(), unit: order(&shop.orders, 0)? } && header.outcome() == Written::Refused(not_yours());
        if names { Ok(()) } else { Err(Failure::unequal("the agent, the cause and the outcome of the refused firing", &(shop.world.automation()?, ("receipt", paid.transaction()), not_yours()), &(one.agent(), caused, header.outcome()))) }
    })
}

// Scenario 3, Sara's wallet: a firing that restates a unit Sara's agent started is refused UnitNotYours until Sara's agent gives
// authority; the owner's authority does not stand in for hers.
#[test]
fn enforced_saras_wallet_is_refused_until_sara_gives_authority_and_the_owners_authority_does_not_stand_in_for_hers() -> Result<(), Failure> {
    run(async {
        let shop = shop(1).await?;
        shop.gives().await?;
        let sara = Sara::new(&shop.world)?;
        shop.world.admits(&shop.lane, &shop.writer, &sara).await?;
        let make = |reason: &str| shop.world.command_of(&sara, reason);
        let (wallet, _pool, authority, commands) = shop.world.pool_and_authority(&make)?;
        for command in commands {
            ok(shop.writer.apply(command).await, "Sara's pool and authority node")?;
        }
        let first = plus(now(&shop, order(&shop.orders, 0)?).await?, SECOND)?;
        ok(shop.writer.apply(shop.world.lapses(order(&shop.orders, 0)?, first)?).await, "the owner's drawer states when it is due")?;
        ok(shop.writer.apply(shop.world.lapses_by(&sara, wallet.unit(), first)?).await, "the wallet states when it is due")?;
        ok(shop.writer.apply(shop.world.declares(shop.world.expiring("salary", STAMP, 1)?).await?).await, "declares the salary kind")?;
        wait_for(&shop, 2).await?;
        let drawer = receipts(&shop.lane.walls, &shop.writer, &shop.world, order(&shop.orders, 0)?).await?;
        let wallet_before = receipts(&shop.lane.walls, &shop.writer, &shop.world, wallet.unit()).await?;
        let refused = shop.refused().await?;
        let lets = World::lets(&make, &authority, &shop.world.automation_unit()?)?;
        ok(shop.writer.apply(lets).await, "Sara gives authority")?;
        let later = plus(now(&shop, order(&shop.orders, 0)?).await?, SECOND)?;
        ok(shop.writer.apply(shop.world.lapses_by(&sara, wallet.unit(), later)?).await, "the wallet states a later time")?;
        wait_for(&shop, 3).await?;
        let wallet_after = receipts(&shop.lane.walls, &shop.writer, &shop.world, wallet.unit()).await?;
        if drawer == [1] && wallet_before.is_empty() && refused == 1 && wallet_after == [1] {
            Ok(())
        } else {
            Err(Failure::unequal("the receipts of the owner's drawer, of the wallet before and after, and the refusals", "[1], [], [1] and 1", &(drawer, wallet_before, wallet_after, refused)))
        }
    })
}

// Scenario 4 in two walls: the owner's authority in one wall does not reach another wall's units.
#[test]
fn isolated_the_authority_an_owner_gives_in_one_wall_does_not_reach_a_firing_in_another() -> Result<(), Failure> {
    run(async {
        let lane = crate::shared::lane().await?;
        let a = shop_on(lane.clone(), 1).await?;
        let b = shop_on(lane, 1).await?;
        a.gives().await?;
        a.follows().await?;
        b.follows().await?;
        ok(a.writer.apply(a.world.pays(order(&a.orders, 0)?)?).await, "paid in wall A")?;
        ok(b.writer.apply(b.world.pays(order(&b.orders, 0)?)?).await, "paid in wall B")?;
        let (in_a, in_b) = (receipts(&a.lane.walls, &a.writer, &a.world, order(&a.orders, 0)?).await?, receipts(&b.lane.walls, &b.writer, &b.world, order(&b.orders, 0)?).await?);
        if in_a == [1] && in_b.is_empty() && a.refused().await? == 0 && b.refused().await? == 1 { Ok(()) } else { Err(Failure::unequal("the receipts and refusals of wall A and of wall B", "[1] and 0, none and 1", &((in_a, a.refused().await?), (in_b, b.refused().await?)))) }
    })
}

// Scenario 2, revoke, replayed: the record of an applied firing, a revoke and a refused firing replays to the same rows.
#[test]
fn deterministic_a_replay_gives_the_same_applications_and_refusals_of_the_firings_before_and_after_a_revoke() -> Result<(), Failure> {
    run(async {
        let shop = shop(2).await?;
        shop.gives().await?;
        shop.follows().await?;
        ok(shop.writer.apply(shop.world.pays(order(&shop.orders, 0)?)?).await, "paid on the first order")?;
        shop.takes_back().await?;
        ok(shop.writer.apply(shop.world.pays(order(&shop.orders, 1)?)?).await, "paid on the second order")?;
        let record = Record::read(&shop.lane.walls, &shop.writer).await?;
        let other = shop.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        let triggers_held = triggers(&shop.lane.walls, &shop.writer).await?.len();
        if found.is_empty() && shop.refused().await? == 1 && triggers_held == 18 { Ok(()) } else { Err(Failure::unequal("the differences of the replay, the triggers and the refusals", "none, 18 and 1", &(found, triggers_held, shop.refused().await?))) }
    })
}
