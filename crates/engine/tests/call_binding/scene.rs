//! What the checks share: a project wall that declares the kinds of a sale, a business wall that moves to them, and the call of the
//! operation kind `sale`. The kind `sale` has typed parameters `price` (an Amount), `note` (a Text) and `opened` (a Text), and four
//! bound steps: start the unit `sale` under "sale unit" stating the price and the note; start the unit `shop` under "shop unit";
//! begin a node of the kind "ledger" with `sale` and `shop` as members, stating its state from `opened`; and move the price from `sale`
//! to `shop`. A caller gives the three arguments and nothing else.

use unit::records::Stateful;
use crate::common::{Lane, Sealed, World, lane, ok, rows, shown};
use engine::bind::Param;
use sea_query::{Expr, ExprTrait, PostgresQueryBuilder, Query, UpdateStatement};
use sqlx::postgres::PgPoolOptions;
use store::stored::Cell;
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::grant::Call;
use engine::kind_rules::carried::Carried;
use engine::writer::{Clock, Writer};
use record::start::Start;
use record::value::{HoldingRow, Permit, Sides};
use seal::publish::Publication;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::{Operation, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
pub(crate) use fixture::carry::carry;
pub(crate) use fixture::carry::Project;

/// The kind of the unit a sale starts: it may owe and hold gold.
pub(crate) const SALE_UNIT: &str = "sale unit";
/// The kind of the unit a sale pays: it may hold gold.
pub(crate) const SHOP_UNIT: &str = "shop unit";
/// The kind of the unit a sale starts that may hold gold and never owe it.
pub(crate) const HELD_UNIT: &str = "held sale unit";
/// The kind of the node a sale begins.
pub(crate) const LEDGER: &str = "ledger";
/// The operation kind: two units, a node and a path.
pub(crate) const SALE: &str = "sale";
/// The operation kind whose first unit may not owe: its path is refused after its starts and its node are judged.
pub(crate) const HELD_SALE: &str = "held sale";

/// The attributes the kinds name besides the wall's state and measure.
#[derive(Debug, Clone)]
pub(crate) struct Names {
    pub(crate) price: Uuid,
    pub(crate) note: Uuid,
}

/// A project wall and a business wall on one database.
#[derive(Debug)]
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) project: World,
    pub(crate) pwriter: Writer,
    pub(crate) defines: fixture::ProjectWall,
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) names: Names,
    /// The project's sealed acts that declared the kind versions the wall may move to.
    pub(crate) sealed: Sealed,
}

/// The price a test sells at, in minor units.
pub(crate) const PRICE: i64 = 1_250;

/// The kind of a unit that states a price and a note, in the state "active"; `sides` says what it may do with gold.
fn entity(state: Uuid, names: &Names, gold: Uuid, sides: Sides) -> Result<Entity, String> {
    let kept = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open)
        .and_then(|entity| entity.with(names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.note, Sensitivity::NotSensitive))
        .map_err(shown)?;
    kept.valued(sides).measuring(gold).map_err(shown)
}

/// The kind of the node a sale begins: "open", holding members in the state "active", with no count rule.
fn ledger(state: Uuid) -> Result<Membership, String> {
    Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)
}

impl Scene {
    /// The operation kind `sale` with its four bound steps; `starts` is the kind its first unit is started under, and with `paying` the
    /// last step moves the price from that unit to the shop.
    pub(crate) fn sale_kind(&self, starts: &str, paying: bool) -> Result<Operation, String> {
        let (state, gold) = (self.world.attribute, self.world.measure);
        let mut steps = vec![
            Bound::start("sale", starts, &[(self.names.price, "price"), (self.names.note, "note")]).map_err(shown)?,
            Bound::start("shop", SHOP_UNIT, &[]).map_err(shown)?,
            Bound::join(LEDGER, "sale", &["shop"], &[(state, "opened")]).map_err(shown)?,
        ];
        if paying {
            steps.push(Bound::path(gold, "price", "sale", "shop").map_err(shown)?);
        }
        let grant = if paying { Primitive::Move } else { Primitive::Join };
        Operation::declared(&[("price", unit::operations::ParameterType::Fact(FactType::Amount)), ("note", unit::operations::ParameterType::Fact(FactType::Text)), ("opened", unit::operations::ParameterType::Fact(FactType::Text))], grant, steps, &[]).map_err(shown)
    }

    /// A project and a business wall, founded, the business wall declaring nothing yet (a replay starts from here).
    pub(crate) async fn bare() -> Result<Self, String> {
        let lane = lane().await?;
        let names = Names { price: base::id::issue(), note: base::id::issue() };
        let mut world = World::generic();
        let mut projected = world.project_world();
        projected.founded_with = Self::project_facts(&names)?;
        let (project, pwriter, defines) = lane.found_project(projected, Clock::System).await?;
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        Ok(Self { lane, project, pwriter, defines, world, writer, names, sealed: Sealed::new() })
    }

    /// The command that declares the attributes and the measure the kinds name.
    pub(crate) fn setup(&self) -> Result<DeclaringCommand, String> {
        self.named(self.world.bootstrap()?)
    }

    /// `declaring` with every attribute the kinds name besides the wall's state declared.
    fn named(&self, declaring: DeclaringCommand) -> Result<DeclaringCommand, String> {
        let mut declaring = declaring;
        for fact in Self::facts(&self.names)? {
            declaring = declaring.declaring(Declare::Fact(fact));
        }
        Ok(declaring)
    }

    /// Every attribute the kinds name besides the wall's state, each with its limits: the one list the business wall's setup and the
    /// project's founding read.
    fn facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        let amounts = StatedLimits::amount(0, 9_000_000_000_000_000);
        Ok(vec![
            FactDeclaration::parse(&names.price.to_string(), &amounts).map_err(shown)?,
            FactDeclaration::parse(&names.note.to_string(), &World::any_text()).map_err(shown)?,
        ])
    }

    /// What the project wall's founding declares beside the state, which its agent kind declares by the world's attribute: every
    /// attribute the kinds name, so the declaration door (JG056) admits each kind it carries, with no act after the founding.
    fn project_facts(names: &Names) -> Result<Vec<FactDeclaration>, String> {
        Self::facts(names)
    }

    /// A project and a business wall that declares what the kinds name and holds every kind of a sale, the operation `sale` at version 1.
    pub(crate) async fn selling() -> Result<Self, String> {
        let scene = Self::bare().await?;
        ok(scene.writer.apply(scene.setup()?).await, "the wall declares the attributes and the measure")?;
        let (state, gold) = (scene.world.attribute, scene.world.measure);
        let both = Sides::declare(Permit::Allowed, Permit::Allowed);
        let hold_only = Sides::declare(Permit::Refused, Permit::Allowed);
        let _sale = scene.hold(SALE_UNIT, entity(state, &scene.names, gold, both.clone())?).await?;
        let _shop = scene.hold(SHOP_UNIT, entity(state, &scene.names, gold, both.clone())?).await?;
        let _held = scene.hold(HELD_UNIT, entity(state, &scene.names, gold, hold_only)?).await?;
        let _node = scene.hold(LEDGER, ledger(state)?).await?;
        let _kind = scene.hold(SALE, scene.sale_kind(SALE_UNIT, true)?).await?;
        let _held_sale = scene.hold(HELD_SALE, scene.sale_kind(HELD_UNIT, true)?).await?;
        Ok(scene)
    }

    /// The command by which the wall moves to `version`.
    pub(crate) fn moving<B: Body + Clone>(&self, version: &Version<B>) -> Result<Command, String> {
        carry(&self.world, &Carried::moved(self.pwriter.wall(), version, self.sealed.of(version)?, &self.covers()?).map_err(shown)?)
    }

    /// The proof that declarations stand for the state and every attribute the kinds of this scene name.
    fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        let mut all = vec![FactDeclaration::parse(&self.world.attribute.to_string(), &World::any_text()).map_err(shown)?];
        all.extend(Self::project_facts(&self.names)?);
        Ok(all)
    }

    /// A start of a unit of the entity kind `name` (version 1, held with `sides`), stating nothing yet: the kind gives the start its sides.
    pub(crate) fn unit_start(&self, name: &str, sides: record::value::Sides) -> Result<engine::command::Starting, String> {
        let version = self.version_of(name, entity_for(self.world.attribute, &self.names, self.world.measure, sides)?)?;
        engine::command::Starting::of_version(&version).map_err(shown)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(version, &self.covers()?).map_err(shown)?)?, version, "the project declares a kind").await
    }

    /// The project declares `version` 1 of `name`, then the wall moves to it.
    pub(crate) async fn hold<B: Body + Clone>(&self, name: &str, body: B) -> Result<Version<B>, String> {
        let (_shelf, version) = Shelf::<B>::of(self.pwriter.wall()).declared(name, body).map_err(shown)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?).map_err(shown)?)?, &version, "the project declares a kind").await?;
        self.take(&version).await?;
        Ok(version)
    }

    /// The project declares one more version of `name` after `earlier`, and nothing else.
    pub(crate) async fn declare_next<B: Body + Clone>(&self, name: &str, earlier: &Version<B>, body: B) -> Result<Version<B>, String> {
        let mut stored = Vec::new();
        earlier.body().put(&mut stored);
        let shelf = Shelf::<B>::restored_from(self.pwriter.wall(), &[(B::CLASS.number(), earlier.name().to_owned(), earlier.version(), stored)]).map_err(shown)?;
        let (_shelf, version) = shelf.declared(name, body).map_err(shown)?;
        self.sealed.declared(&self.lane.walls, &self.pwriter, carry(&self.project, &self.defines.defines(&version, &self.covers()?).map_err(shown)?)?, &version, "the project declares the next version").await?;
        Ok(version)
    }

    /// The wall moves to `version`.
    pub(crate) async fn take<B: Body + Clone>(&self, version: &Version<B>) -> Result<(), String> {
        ok(self.writer.apply(self.moving(version)?).await, "the wall moves to a kind")
    }

    /// The arguments of a sale at `price`.
    pub(crate) fn arguments(price: i64) -> Result<Vec<(&'static str, FactValue)>, String> {
        Ok(vec![("price", FactValue::amount(price).map_err(shown)?), ("note", FactValue::text("a note").map_err(shown)?), ("opened", FactValue::text("open").map_err(shown)?)])
    }

    /// A call of the operation kind `kind` at `version`, its trigger signed under `grant`, with `arguments`.
    pub(crate) fn calls(&self, kind: &str, version: i64, grant: Primitive, arguments: &[(&str, FactValue)]) -> Result<Call, String> {
        Call::new(self.world.received()?, String::from("sells"), kind, version, grant, arguments).map_err(shown)
    }

    /// A sale at `price`: the call of `sale` at version 1.
    pub(crate) fn sells(&self, price: i64) -> Result<Call, String> {
        self.calls(SALE, 1, Primitive::Move, &Self::arguments(price)?)
    }

    /// The units the wall started, read back: each with the kind and version its start row holds.
    pub(crate) async fn held_starts(&self) -> Result<Vec<Start<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::start::StartColumn::Table).await
    }

    /// Every holding row of the wall, read back.
    pub(crate) async fn holdings(&self) -> Result<Vec<HoldingRow<Read>>, String> {
        rows(&self.lane.walls, &self.writer, store::record::value::HoldingColumn::Table).await
    }

    /// What `unit` holds in `measure`: the sum of the amounts of its holding rows.
    pub(crate) async fn balance(&self, unit: Uuid, held: Uuid) -> Result<i64, String> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.unit() == unit && row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| String::from("a balance overflowed"))?;
        }
        Ok(sum)
    }

    /// The sum of the amounts of every holding row of `measure`: what the whole wall holds in it.
    pub(crate) async fn held_in(&self, held: Uuid) -> Result<i64, String> {
        let mut sum = 0_i64;
        for row in self.holdings().await?.iter().filter(|row| row.measure() == held) {
            sum = sum.checked_add(row.amount()).ok_or_else(|| String::from("a sum overflowed"))?;
        }
        Ok(sum)
    }

    /// The findings of the seal's verification of `writer`'s wall.
    pub(crate) async fn findings(&self, writer: &Writer) -> Result<usize, String> {
        Ok(self.lane.walls.verify(writer, &Publication::Nothing).await.map_err(shown)?.findings().len())
    }
}

impl Scene {
    /// Runs `statement`, an update built around the engine (the engine has none), and returns the rows it touched.
    pub(crate) async fn around(&self, statement: &UpdateStatement) -> Result<u64, String> {
        let pool = PgPoolOptions::new().max_connections(2).connect(&self.lane.url).await.map_err(shown)?;
        let (sql, values) = statement.build(PostgresQueryBuilder);
        let mut query = sqlx::query(&sql);
        for value in values.0 {
            query = Param::of(value).map_err(shown)?.bind(query);
        }
        let done = query.execute(&pool).await.map_err(shown)?;
        pool.close().await;
        Ok(done.rows_affected())
    }

    /// Changes the amount of every holding row of `unit`, around the engine; the rows touched.
    pub(crate) async fn forge_holding(&self, unit: Uuid, amount: i64) -> Result<u64, String> {
        let mut update = Query::update();
        let statement = update
            .table(store::record::value::HoldingColumn::Table)
            .value(store::record::value::HoldingColumn::Amount, Expr::val(Cell::Int(amount).value()))
            .and_where(Expr::col(store::record::value::HoldingColumn::Unit).eq(Expr::val(Cell::Id(unit).value())));
        self.around(statement).await
    }
}

/// The command as a front delivers it: signed by its origin under the grant the command names, and sent with that trigger.
impl Scene {
    pub(crate) fn delivered(command: &Command) -> Result<Command, String> {
        let received = command.signed().map_err(shown)?;
        Ok(command.clone().delivered(received))
    }
}

/// The commands by which a bare wall moves to the four kinds a sale needs, in the order it needs them.
pub(crate) async fn kinds_of(scene: &Scene) -> Result<Vec<Command>, String> {
    let (state, gold) = (scene.world.attribute, scene.world.measure);
    let both = Sides::declare(Permit::Allowed, Permit::Allowed);
    let sale_unit = scene.version_of(SALE_UNIT, entity(state, &scene.names, gold, both.clone())?)?;
    let shop_unit = scene.version_of(SHOP_UNIT, entity(state, &scene.names, gold, both.clone())?)?;
    let ledgers = scene.version_of(LEDGER, ledger(state)?)?;
    let sale = scene.version_of(SALE, scene.sale_kind(SALE_UNIT, true)?)?;
    scene.declare(&sale_unit).await?;
    scene.declare(&shop_unit).await?;
    scene.declare(&ledgers).await?;
    scene.declare(&sale).await?;
    Ok(vec![scene.moving(&sale_unit)?, scene.moving(&shop_unit)?, scene.moving(&ledgers)?, scene.moving(&sale)?])
}

/// The 99th percentile of `times` (sorted here), in microseconds.
pub(crate) fn p99(times: &mut [u128]) -> Result<u128, String> {
    times.sort_unstable();
    let place = times.len().saturating_mul(99).checked_div(100).ok_or_else(|| String::from("no time"))?;
    times.get(place).copied().ok_or_else(|| String::from("no times were taken"))
}

/// How many of `count` were done in `ms` milliseconds, a second.
pub(crate) fn per_second(count: usize, ms: u128) -> Result<u128, String> {
    u128::try_from(count).map_err(shown)?.saturating_mul(1000).checked_div(ms).ok_or_else(|| String::from("no time passed"))
}

/// The kind of a unit that states a price and a note, for the tests of the unit parameter (`entity`, shared by the file beside it).
pub(crate) fn entity_for(state: Uuid, names: &Names, gold: Uuid, sides: Sides) -> Result<Entity, String> {
    entity(state, names, gold, sides)
}

/// The kind of a node that holds members in the state "active", for the tests of the unit parameter (`ledger`).
pub(crate) fn ledger_for(state: Uuid) -> Result<Membership, String> {
    ledger(state)
}

impl Project for Scene {
    fn project(&self) -> Uuid {
        self.pwriter.wall()
    }
}
