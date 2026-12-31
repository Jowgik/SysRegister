//! A new version's rule does not judge the units made under the version before it (founder, 2026-12-29: "for a kind with newer rule must
//! be compatible with the older rule for retirement period. if the rule changes abruptly, the developer can force update previous rules
//! too but both histories must be audited"; "yes"; design.md 4.7). A version that adds a rule reading who acts is moved to over standing
//! units; each later act on such a unit is judged under it; and a data step the developer signs brings old units under it in the move's own
//! act, both histories in the record. Each check runs on a database of its own on the server `DATABASE_URL` names; no assert macro
//! (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Starting};
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::kinds::HeldKind;
use engine::kind_rules::refusal::Rule as KindRule;
use engine::kind_rules::suggest::{Breaks, Suggestion};
use engine::recorded::Record;
use fixture::carry::{Carrier as _, declares};
use fixture::lane::{Founded, Lane, found, lane, versions_of};
use fixture::listing::{listing, stated, stepping};
use fixture::outcome::{applied, ok, refused, run};
use fixture::world::World;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Holder, Operand, Operator, Rule};
use seal::publish::Publication;
use support::failure::{Failure, none, same};
use unit::records::{Entity, Stateful as _};
use unit::refusal::Refusal as UnitRefusal;
use unit::shelf::{Shelf, Version};

/// The refusal of an act the rule of `other_hand` does not hold for.
const SAME_AGENT: UnitRefusal = UnitRefusal::Operator(OperatorRefusal::MustDiffer);

/// A version of "listing" and the project's sealed act that declared it.
struct Declared {
    version: Version<Entity>,
    sealed: Declaring,
}

/// A wall that holds version 1 of "listing", with two units made under it, and two later versions its project declared: `same_hand` holds
/// each act on a listing to the agent that last stated its state, `other_hand` to another agent than that one.
struct Window {
    lane: Lane,
    founded: Founded,
    same_hand: Declared,
    other_hand: Declared,
    units: [Uuid; 2],
}

/// "listing" of `state`, ruled so that the act's agent stands in `relation` to the agent that last stated the listing's state.
fn ruled(state: Uuid, relation: Operator) -> Result<Entity, Failure> {
    let rule = Rule::declared(Operand::ActAgent, relation, Operand::AgentOfEarlier { holder: Holder::Unit, attribute: state })?;
    Ok(listing(state, &[("open", "sold"), ("sold", "open")])?.ruled(rule)?)
}

impl Window {
    async fn made() -> Result<Self, Failure> {
        let lane = lane().await?;
        let founded = found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>()).await?;
        let project = founded.project.as_deref().ok_or_else(|| Failure::missing("project of the founded wall", &founded.world.wall))?;
        let state = founded.world.attribute;
        let (shelf, plain) = Shelf::<Entity>::of(project.world.wall).declared("listing", listing(state, &[("open", "sold"), ("sold", "open")])?)?;
        let (shelf, same_hand) = shelf.declared("listing", ruled(state, Operator::Equal)?)?;
        let (_shelf, other_hand) = shelf.declared("listing", ruled(state, Operator::NotEqual)?)?;
        let first = declares(&lane.walls, project, &plain).await?;
        let second = declares(&lane.walls, project, &same_hand).await?;
        let third = declares(&lane.walls, project, &other_hand).await?;
        ok(founded.writer.apply(founded.world.carries(&plain, first)?).await, "the wall moves to version 1, which declares no rule")?;
        let starts = [Starting::of_version(&plain)?.stating(stated(state, "open")?), Starting::of_version(&plain)?.stating(stated(state, "open")?)];
        for start in &starts {
            ok(founded.writer.apply(founded.world.starts(start)?).await, "a listing starts under version 1")?;
        }
        let units = starts.map(|start| start.unit());
        Ok(Self { lane, founded, same_hand: Declared { version: same_hand, sealed: second }, other_hand: Declared { version: other_hand, sealed: third }, units })
    }

    /// The act that moves the wall to `to` with a data step that sells each of `sold`.
    fn moving(&self, to: &Declared, sold: &[Uuid]) -> Result<Command, Failure> {
        let mut command = self.founded.world.carries(&to.version, to.sealed.clone())?;
        for unit in sold {
            command = command.changing(Changing::new(*unit).stating(stated(self.founded.world.attribute, "sold")?));
        }
        Ok(command)
    }

    /// The version of "listing" the wall holds.
    async fn holds(&self, want: i64, what: &'static str) -> Result<(), Failure> {
        let kinds = self.founded.writer.kinds().await?;
        same(what, &kinds.in_force("listing").map(HeldKind::version), &Some(want))
    }

    /// The versions of each unit, in the order of `units`.
    async fn versions(&self) -> Result<[Vec<i64>; 2], Failure> {
        let [first, second] = self.units;
        Ok([versions_of(&self.lane.walls, &self.founded.writer, first).await?, versions_of(&self.lane.walls, &self.founded.writer, second).await?])
    }

    /// The seal finds nothing wrong, and every stored command run again makes the rows the wall holds.
    async fn replays(&self) -> Result<(), Failure> {
        let writer = &self.founded.writer;
        none("what the seal finds", self.lane.walls.verify(writer, &Publication::Nothing).await?.findings())?;
        let second = self.lane.sharing().await?;
        let record = Record::read(&self.lane.walls, writer).await?;
        none("what the determinism check finds", &Box::pin(record.check(&second.walls)).await?)
    }
}

#[test]
fn compatible_a_version_that_adds_a_rule_of_who_acts_is_moved_to_over_standing_units() -> Result<(), Failure> {
    run(async {
        let wall = Box::pin(Window::made()).await?;
        wall.holds(1, "the version in force before the move").await?;
        ok(wall.founded.writer.apply(wall.moving(&wall.same_hand, &[])?).await, "the move over two standing units")?;
        wall.holds(2, "the version in force after the move").await?;
        same("the versions of the units the move does not change", &wall.versions().await?, &[vec![1], vec![1]])?;
        wall.replays().await
    })
}

#[test]
fn enforced_a_later_act_on_a_standing_unit_is_judged_under_the_new_rule() -> Result<(), Failure> {
    run(async {
        let wall = Box::pin(Window::made()).await?;
        let (world, writer, [unit, other]) = (&wall.founded.world, &wall.founded.writer, wall.units);
        ok(writer.apply(wall.moving(&wall.same_hand, &[])?).await, "the move to the version held to the same agent")?;
        ok(writer.apply(stepping(world, unit, "sold")?).await, "the agent that opened the listing sells it")?;
        ok(writer.apply(wall.moving(&wall.other_hand, &[])?).await, "the move to the version held to another agent")?;
        let _refused = refused(writer.apply(stepping(world, other, "sold")?).await, &Cause::Kind(KindRule::Unit(SAME_AGENT)), "the agent that opened the other listing sells it")?;
        same("the versions of the units, one act on the first and none on the other", &wall.versions().await?, &[vec![1, 2], vec![1]])?;
        wall.replays().await
    })
}

#[test]
fn audited_a_signed_data_step_brings_old_units_under_the_new_rule_and_both_histories_stay() -> Result<(), Failure> {
    run(async {
        let wall = Box::pin(Window::made()).await?;
        let done = applied(wall.founded.writer.apply(wall.moving(&wall.same_hand, &wall.units)?).await, "the move with a data step the agent signs")?;
        same("the versions of the units, the one before the step and the step's", &wall.versions().await?, &[vec![1, 2], vec![1, 2]])?;
        let mut brought: Vec<Uuid> = done.versions().iter().map(record::state::VersionRow::unit).collect();
        let mut want = wall.units.to_vec();
        brought.sort();
        want.sort();
        same("the units the move's own act made a version of", &brought, &want)?;
        let record = Record::read(&wall.lane.walls, &wall.founded.writer).await?;
        let steps = record.acts().iter().filter(|act| act.id() == done.transaction()).count();
        same("the acts of the record that are the step", &steps, &1)?;
        wall.replays().await
    })
}

#[test]
fn enforced_a_data_step_that_breaks_the_new_rule_is_refused_whole_and_names_its_unit() -> Result<(), Failure> {
    run(async {
        let wall = Box::pin(Window::made()).await?;
        let [unit, _untouched] = wall.units;
        let done = refused(wall.founded.writer.apply(wall.moving(&wall.other_hand, &[unit])?).await, &Cause::Kind(KindRule::MoveBreaksUnit), "a data step by the agent that opened the listing")?;
        same("the unit named, the one the step brings and no standing one", done.suggestions(), &[Suggestion::of(unit, Breaks::Refused(SAME_AGENT))][..])?;
        same("the versions of the units after the refusal", &wall.versions().await?, &[vec![1], vec![1]])?;
        wall.holds(1, "the version in force after the refusal").await?;
        wall.replays().await
    })
}
