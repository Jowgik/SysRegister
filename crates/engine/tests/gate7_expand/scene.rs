//! What the checks share: a project wall that declares the kinds and a business wall that moves to them (design.md 4.7), the
//! operation kind `place` of two steps, a Start and a Join and no State, whose Join begins a node stating the node's state from the
//! parameter `opened`, its grant Start; the call of it, which hands in arguments and nothing else, and the primitive acts that start
//! a unit and begin a node of it.

use crate::common::{Lane, Sealed, World, lane, ok, rows, shown};
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Command, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::grant::Call;
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use node::fact::Ask;
use node::link::Beginning;
use record::fact::Stance;
use record::start::Under;
use seal::publish::Publication;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::{Operation, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Version};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The kind of the unit a call starts.
pub(crate) const MEMBER: &str = "member";
/// The kind of the node a call begins.
pub(crate) const GROUP: &str = "group";
/// The operation kind: a Start and a Join, no State step.
pub(crate) const PLACE: &str = "place";
/// The state a begun node states, the argument of `opened`.
pub(crate) const OPEN: &str = "open";
/// The reason every call gives.
pub(crate) const REASON: &str = "places a unit";

/// The kind of a unit in the state "active".
fn member(state: Uuid) -> Result<Entity, String> {
    Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)
}

/// The kind of the node: "open", holding members that are "active", with no count rule.
fn group(state: Uuid) -> Result<Membership, String> {
    Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &[OPEN], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule(OPEN, "active", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)
}

/// The operation kind `place`: start `unit` under `member`, then begin a node of `group` with it, the node stating its state from the
/// parameter `opened`. Its grant is Start; it has no State step.
pub(crate) fn place(state: Uuid) -> Result<Operation, String> {
    let steps = vec![Bound::start("unit", MEMBER, &[]).map_err(shown)?, Bound::join(GROUP, "unit", &[], &[(state, "opened")]).map_err(shown)?];
    Operation::declared(&[("opened", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &[]).map_err(shown)
}

/// A project and a business wall on one database.
#[derive(Debug)]
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) defines: fixture::ProjectWall,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) sealed: Sealed,
}

impl Scene {
    /// A project and a business wall founded on `lane`, the wall's first agent granted every operation but `withheld`, declaring
    /// nothing yet (a replay starts from here).
    pub(crate) async fn on(lane: Lane, withheld: &[Primitive]) -> Result<Self, String> {
        let mut world = World::generic();
        world.withheld = withheld.to_vec();
        let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, defines, world, writer, sealed: Sealed::new() })
    }

    /// As `on`, on a lane of its own, every operation granted.
    pub(crate) async fn bare() -> Result<Self, String> {
        Self::on(lane().await?, &[]).await
    }

    /// The proof that a declaration stands for the state the kinds name.
    fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        Ok(vec![FactDeclaration::parse(&self.world.attribute.to_string(), &World::any_text()).map_err(shown)?])
    }

    /// The project declares the three kinds; the commands by which the wall then declares its attribute and moves to them, in order.
    pub(crate) async fn making(&self) -> Result<Vec<Command>, String> {
        let state = self.world.attribute;
        let member = self.version_of(MEMBER, member(state)?)?;
        let group = self.version_of(GROUP, group(state)?)?;
        let place = self.version_of(PLACE, place(state)?)?;
        let mut list = vec![self.world.bootstrap()?.into()];
        list.push(self.declared_and_moving(&member).await?);
        list.push(self.declared_and_moving(&group).await?);
        list.push(self.declared_and_moving(&place).await?);
        Ok(list)
    }

    /// The project declares `version`; the command by which the wall moves to it.
    async fn declared_and_moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        let declaring = carry(&self.project, &self.defines.defines(version, &self.covers()?).map_err(shown)?)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, declaring, version, "the project declares a kind").await?;
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?).map_err(shown)?)
    }

    /// The wall applies the commands of `making`.
    pub(crate) async fn make(&self) -> Result<(), String> {
        for command in self.making().await? {
            ok(self.writer.apply(command).await, "the wall declares its attribute and moves to a kind")?;
        }
        Ok(())
    }

    /// A business wall that declares its attribute and holds the three kinds, every operation granted.
    pub(crate) async fn new() -> Result<Self, String> {
        Self::holding_on(lane().await?, &[]).await
    }

    /// As `new`, on `lane`, the first agent granted none of `withheld`.
    pub(crate) async fn holding_on(lane: Lane, withheld: &[Primitive]) -> Result<Self, String> {
        let scene = Self::on(lane, withheld).await?;
        scene.make().await?;
        Ok(scene)
    }

    /// The arguments of a call that opens its node in `state`.
    pub(crate) fn opened(state: &str) -> Result<Vec<(&'static str, FactValue)>, String> {
        Ok(vec![("opened", FactValue::text(state).map_err(shown)?)])
    }

    /// The call of `place` at `version` under the grant Start, with `arguments`: what a caller hands in, and nothing else.
    pub(crate) fn call_at(&self, version: i64, arguments: &[(&str, FactValue)]) -> Result<Command, String> {
        Ok(Call::new(self.world.received()?, String::from(REASON), PLACE, version, Primitive::Start, arguments).map_err(shown)?.into())
    }

    /// The call of `place` at version 1, opening its node in "open".
    pub(crate) fn call(&self) -> Result<Command, String> {
        self.call_at(1, &Self::opened(OPEN)?)
    }

    /// The node a call's expansion begins: the first node of the call's transaction (the kind's one Join), whose id the wall, the
    /// transaction and the position give.
    pub(crate) fn node_of(&self, command: &Command) -> Result<Uuid, String> {
        let starting = self.member_start()?;
        Ok(Beginning::by(self.writer.wall(), command.transaction(), 0, &starting, Under::of(GROUP, 1).map_err(shown)?).map_err(shown)?.id())
    }

    /// A start of a unit of `member` at version 1, in its state "active".
    pub(crate) fn member_start(&self) -> Result<Starting, String> {
        let version = self.version_of(MEMBER, member(self.world.attribute)?)?;
        Ok(Starting::of_version(&version).map_err(shown)?.stating(FactAsk::new(self.world.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert)))
    }

    /// The primitive start of `member`: one primitive, Start.
    pub(crate) fn starts(&self, member: &Starting) -> Result<Command, String> {
        Ok(self.world.command("starts a unit", Vec::new())?.starting(member.clone()))
    }

    /// The primitive act of no kind that begins a node of `member`, a unit the wall holds, stating the node's state: one primitive,
    /// Join, and the node's id.
    pub(crate) fn begins(&self, member: &Starting) -> Result<(Command, Uuid), String> {
        let command = self.world.command("begins a node", Vec::new())?;
        let node = Beginning::by(self.writer.wall(), command.transaction(), 0, member, Under::of(GROUP, 1).map_err(shown)?).map_err(shown)?;
        let node = node.stating(Ask::Fact { attribute: self.world.attribute, value: FactValue::text(OPEN).map_err(shown)? });
        let id = node.id();
        Ok((command.beginning(node), id))
    }

    /// The command as a front delivers it: signed by its origin under the grant the command names, and sent with that trigger.
    pub(crate) fn delivered(command: &Command) -> Result<Command, String> {
        let received = command.signed().map_err(shown)?;
        Ok(command.clone().delivered(received))
    }

    /// The units the wall started, read back.
    pub(crate) async fn start_rows(&self) -> Result<Vec<record::start::Start<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// The nodes of the wall, read back.
    pub(crate) async fn nodes(&self) -> Result<Vec<node::Header<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::node::Column::Table).await
    }

    /// The node facts of the wall, read back.
    pub(crate) async fn node_facts(&self) -> Result<Vec<node::FactRow<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::node::FactColumn::Table).await
    }

    /// The last version of `node` and the version its current row names.
    pub(crate) async fn node_versions(&self, node: Uuid) -> Result<(Option<i64>, Option<i64>), String> {
        let versions: Vec<node::VersionRow<Read>> = rows(&self.lane.walls, &self.writer, store::node::VersionColumn::Table).await?;
        let current: Vec<node::Current<Read>> = rows(&self.lane.walls, &self.writer, store::node::CurrentColumn::Table).await?;
        Ok((versions.iter().filter(|row| row.node() == node).map(node::VersionRow::version).max(), current.iter().find(|row| row.node() == node).map(node::Current::version)))
    }

    /// The facts `node` holds, each as its attribute, its value's bytes and its transaction.
    pub(crate) async fn facts_of(&self, node: Uuid) -> Result<Vec<(Uuid, Vec<u8>, Uuid)>, String> {
        Ok(self.node_facts().await?.iter().filter(|row| row.node() == node).map(|row| (row.fact().attribute(), row.fact().value().encode(), row.tx())).collect())
    }

    /// The findings of the seal's verification of the wall.
    pub(crate) async fn findings(&self) -> Result<usize, String> {
        Ok(self.lane.walls.verify(&self.writer, &Publication::Nothing).await.map_err(shown)?.findings().len())
    }
}

impl Project for Scene {
    fn project(&self) -> Uuid {
        self.pwriter.wall()
    }
}
