//! The approval unit (founder-rulings.md#atoms-and-units, 2026-11-12, "do you want node as an unit too? it would make sense as
//! approval has no unit. node then can become the approval/permission unit that holds the action, trigger, transaction units";
//! founder-rulings.md#transaction, answer 2: "an approval is a fact of that node"): the deciding act's node realized, its
//! decision a yes or no fact of that node. Every check goes through the engine's one typed door (`Writer::apply`); no row is
//! written by hand ("no direct row write. go through engine"). The one hand on a row is the tampering of the seal check, done as
//! a superuser outside the engine, as `crates/engine/tests/bars/sealed.rs` does. A limit in a declaration here is this test's own
//! input: a yes or no is declared with the two values it has, 0 and 1, or with only 1 where a check needs a narrower wall; no
//! number is a ruled one. Each test names the bar it proves and returns `Result<(), String>`.

//! The units these checks start are units of a kind of their own, as a developer builds one: the project wall declares the Entity
//! kind "approved item" (its state and the facts its units state), and the wall of the scene moves to it. The Agent kind is the kind
//! of the wall's first agent only.

use unit::records::Stateful;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::id::{self, Uuid};
use node::fact::{Ask, Decision};
use node::member::Member;
use node::{FactRow as NodeFactRow, Header as NodeHeader, Node, VersionRow as NodeVersionRow};
use store::node::FactColumn as NodeFactColumn;
use base::id as attribute;
use base::fact::FactValue;
use record::fact::Stance;
use base::text;
use store::stored::Cell;
use engine::bind::Param;
use engine::command::{Command, FactAsk, Starting};
use engine::kind_rules::carried::Carried;
use engine::refusal::Refusal;
use engine::read::Read;
use engine::walls::Walls;
use sea_query::{Expr, PostgresQueryBuilder, Query};
use seal::publish::Publication;
use seal::table::Table as SealTable;
use seal::verify::Finding;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::{PgPool, PgPoolOptions, Postgres};
use std::future::Future;
use test_units::wall::{STATE, Wall, active, applied, refused, shown, standing};
use trigger::claim::Signer;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};

fn run<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// A yes or no declared with the two values it has (0 and 1): this test's own input, the type's whole range.
fn both() -> StatedLimits {
    StatedLimits::yes_no(0, 1)
}

/// A yes or no declared with only yes (1): this test's own input, a wall that allows approval and no rejection.
fn yes_only() -> StatedLimits {
    StatedLimits::yes_no(1, 1)
}

/// A scene: the project wall that declares the kind of the scene's units, the wall of the scene that moved to it, and what a test
/// needs to state acts at it.
struct Scene {
    project: Wall,
    wall: Wall,
    walls: Walls,
    url: String,
    /// The text attribute the scene declared; each start states it.
    name: Uuid,
    /// The kind of the units the scene starts: it describes its state, the name and the attributes a test states beside them.
    kind: Version<Entity>,
}

impl Scene {
    async fn open() -> Result<Self, String> {
        Self::open_describing(&[]).await
    }

    /// A scene whose kind of units also describes `described`, the attributes a test's starts state beside the name, each declared
    /// by the project and by the wall with the limits given.
    async fn open_describing(described: &[(Uuid, StatedLimits)]) -> Result<Self, String> {
        let base = std::env::var("DATABASE_URL").map_err(|failure| format!("DATABASE_URL is not set: {failure}"))?;
        let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
        let url = format!("{server}/approval_{}", id::issue()).replace('-', "");
        Postgres::create_database(&url).await.map_err(shown)?;
        let walls = Walls::connect(&url, 4, engine::keys::empty(), anchor()).await.map_err(shown)?;
        walls.migrate().await.map_err(shown)?;
        let project = Wall::found(&walls).await?;
        let wall = Wall::found_under(&walls, &project, &sealer(project.writer().wall())).await?;
        let name = attribute::issue();
        let mut every = vec![(name, StatedLimits::text(1, 100, engine::declaration::format::every()))];
        every.extend(described.iter().cloned());
        let mut body = Entity::new(STATE, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        for (each, _limits) in &every {
            body = body.with(*each, Sensitivity::NotSensitive).map_err(shown)?;
        }
        let kind = Shelf::<Entity>::of(project.id()).declared("approved item", body).map_err(shown)?.1;
        project.declare(&every, &[], "declares the facts of the approved item").await?;
        let facts = standing(&every)?;
        let declared = project.carry(&Carried::declared(project.id(), &kind, &facts).map_err(shown)?, "declares the approved item").await?;
        let declaring = support::declared_by(&walls, project.writer(), declared, &sealer(project.writer().wall())).await?;
        wall.declare(&every, &[], "declares the facts of the approved item").await?;
        let _act = wall.carry(&Carried::moved(project.id(), &kind, declaring, &facts).map_err(shown)?, "moves to the approved item").await?;
        Ok(Self { project, wall, walls, url, name, kind })
    }

    /// A start of one unit of the scene's kind that states its name.
    fn starting(&self) -> Result<Starting, String> {
        let name = FactValue::text(text::parse("a unit").map_err(shown)?).map_err(shown)?;
        Ok(Starting::of_version(&self.kind).map_err(shown)?.stating(active()?).stating(FactAsk::new(self.name, name, Stance::Assert)))
    }

    fn received(&self) -> Result<Signer, String> {
        self.wall.received()
    }

    /// The declaration of `attribute` with `limits` that the scene's project and wall made for an attribute its kind describes
    /// (`open_describing`).
    fn founded_declaration(attribute: Uuid, limits: &StatedLimits) -> Result<FactDeclaration, String> {
        FactDeclaration::parse(&attribute.to_string(), limits).map_err(shown)
    }

    /// The wall declares `limits` for `attribute`, through the engine.
    async fn declares(&self, attribute: Uuid, limits: &StatedLimits) -> Result<FactDeclaration, String> {
        let declaration = FactDeclaration::parse(&attribute.to_string(), limits).map_err(shown)?;
        self.wall.declare(&[(attribute, limits.clone())], &[], "declares an approval attribute").await?;
        Ok(declaration)
    }

    /// An act whose node states `approval` and that starts one unit with its name.
    fn deciding(&self, approval: Ask) -> Result<Command, String> {
        Ok(self.wall.command("a deciding act")?.stating(approval).starting(self.starting()?))
    }

    /// Every row of one unit's table, read back as the unit's own type through the engine.
    async fn rows<S: store::stored::Reads>(&self) -> Result<Vec<S>, String>
    where
        Refusal: From<S::Refusal>,
    {
        let select = &Read::<S>::of().map_err(shown)?;
        self.walls.select::<S>(self.wall.writer(), select).await.map_err(shown)
    }

    /// Every node of the wall, assembled from its row, its version and its fact rows (the assembly checks the version's leaf
    /// against the fields and facts it holds).
    async fn nodes(&self) -> Result<Vec<Node<base::fact::Fact, base::mark::Read>>, String> {
        let headers: Vec<NodeHeader<base::mark::Read>> = self.rows().await?;
        let versions: Vec<NodeVersionRow<base::mark::Read>> = self.rows().await?;
        let facts: Vec<NodeFactRow<base::mark::Read>> = self.rows().await?;
        let mut nodes = Vec::new();
        for header in headers {
            let node = header.id();
            let version = versions.iter().find(|row| row.node() == node).cloned().ok_or_else(|| format!("node {node} has no version"))?;
            let own = facts.iter().filter(|row| row.node() == node).cloned().collect();
            nodes.push(Node::assemble(header, version, own).map_err(shown)?);
        }
        Ok(nodes)
    }

    /// The yes or no values the approval attribute holds at each node, in the order the nodes are read.
    async fn approvals(&self, attribute: Uuid) -> Result<Vec<bool>, String> {
        let mut held = Vec::new();
        for node in self.nodes().await? {
            for fact in node.facts() {
                if fact.attribute() == attribute {
                    match fact.value() {
                        FactValue::YesNo { 0: flag, .. } => held.push(*flag),
                        FactValue::Time { .. } | FactValue::Amount { .. } | FactValue::Text { .. } | FactValue::Bytes { .. } | FactValue::Number { .. } | FactValue::Decimal { .. } => {
                            return Err(String::from("an approval held as a value that is not a yes or no"));
                        }
                    }
                }
            }
        }
        Ok(held)
    }
}

/// Bar correct: an act's node states an approval declared as a yes or no, a rejection is the other value, and each reads
/// back through the node's own state as it was stated.
#[test]
fn correct_an_approval_declared_as_a_yes_or_no_reads_back_through_the_node_as_stated() -> Result<(), String> {
    run(async {
        let scene = Scene::open().await?;
        let attribute = attribute::issue();
        let declaration = scene.declares(attribute, &both()).await?;
        for decision in [Decision::Approved, Decision::Rejected] {
            applied(scene.wall.writer().apply(scene.deciding(Ask::from(declaration.approve(decision).map_err(shown)?))?).await, "an act that states a decision")?;
        }
        let mut held = scene.approvals(attribute).await?;
        held.sort_unstable();
        if held == [false, true] { Ok(()) } else { Err(format!("the approvals read back are {held:?}, not one rejected and one approved")) }
    })
}

/// Bar enforced: an approval is held to its wall's declaration. One stated under an attribute the wall declared as a text
/// is refused with JG060, a no where the wall allows only yes with JG084, one under an attribute the wall never declared
/// with JG056; each beside the approval the declaration admits.
#[test]
fn enforced_an_approval_is_held_to_its_declaration_jg060_jg084_jg056() -> Result<(), String> {
    run(async {
        let scene = Scene::open().await?;
        let (good, text, narrow, unknown) = (attribute::issue(), attribute::issue(), attribute::issue(), attribute::issue());
        let local = |attribute: Uuid| FactDeclaration::parse(&attribute.to_string(), &both()).map_err(shown);
        let declared = scene.declares(good, &both()).await?;
        applied(scene.wall.writer().apply(scene.deciding(Ask::from(declared.approve(Decision::Approved).map_err(shown)?))?).await, "an approval of a yes or no")?;
        // The wall declares `text` as a text; the approval is checked against a yes or no of the same attribute made outside the wall.
        let _kept = scene.declares(text, &StatedLimits::text(0, 100, engine::declaration::format::every())).await?;
        let mistyped = local(text)?.approve(Decision::Approved).map_err(shown)?;
        refused(scene.wall.writer().apply(scene.deciding(Ask::from(mistyped))?).await, "JG060", "an approval under an attribute declared as a text")?;
        // The wall allows only yes under `narrow`; a rejection checked against a wider declaration made outside the wall is refused.
        let wall_only_yes = scene.declares(narrow, &yes_only()).await?;
        let rejected = local(narrow)?.approve(Decision::Rejected).map_err(shown)?;
        refused(scene.wall.writer().apply(scene.deciding(Ask::from(rejected))?).await, "JG084", "a rejection where the wall allows only yes")?;
        let approved = wall_only_yes.approve(Decision::Approved).map_err(shown)?;
        applied(scene.wall.writer().apply(scene.deciding(Ask::from(approved))?).await, "an approval where the wall allows only yes")?;
        // An attribute the wall never declared.
        let stranger = local(unknown)?.approve(Decision::Approved).map_err(shown)?;
        refused(scene.wall.writer().apply(scene.deciding(Ask::from(stranger))?).await, "JG056", "an approval under an attribute never declared")?;
        // The declaration's own check refuses a decision it does not allow, before the engine is asked.
        match wall_only_yes.approve(Decision::Rejected) {
            Err(_refusal) => Ok(()),
            Ok(_approval) => Err(String::from("a rejection was checked against a declaration that allows only yes")),
        }
    })
}

/// The tampering of the seal check: the stored value of every node fact turned to a no, as a superuser outside the engine.
async fn tamper_node_facts(url: &str) -> Result<(), String> {
    let pool: PgPool = PgPoolOptions::new().max_connections(2).connect(url).await.map_err(shown)?;
    let mut statement = Query::update();
    let built = statement.table(NodeFactColumn::Table).value(NodeFactColumn::Value, Expr::val(Cell::Bytes(FactValue::yes_no(false).encode()).value()));
    let (sql, values) = built.build(PostgresQueryBuilder);
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    let done = query.execute(&pool).await.map_err(shown)?;
    if done.rows_affected() == 0 { Err(String::from("the tampering touched no row")) } else { Ok(()) }
}

/// Bars sealed and immutable: the approval is part of its node's hash. The wall verifies clean with an approval in it, and
/// after the stored approval is turned from yes to no the verifier names the node facts of the commit that stated it, and no
/// other commit.
#[test]
fn sealed_a_changed_approval_row_is_named_by_the_verifier() -> Result<(), String> {
    run(async {
        let scene = Scene::open().await?;
        let attribute = attribute::issue();
        let declaration = scene.declares(attribute, &both()).await?;
        applied(scene.wall.writer().apply(scene.deciding(Ask::from(declaration.approve(Decision::Approved).map_err(shown)?))?).await, "an approval")?;
        let before = scene.walls.verify(scene.wall.writer(), &Publication::Nothing).await.map_err(shown)?;
        if !before.findings().is_empty() {
            return Err(format!("a wall with an approval in it gave findings before any tampering: {:?}", before.findings()));
        }
        // The project that declared the kind verifies alone, as every wall does (design.md 4.7): its own rows are no part of the
        // tampering below, which turns every stored node fact of the database, the project's own among them.
        let declared = scene.walls.verify(scene.project.writer(), &Publication::Nothing).await.map_err(shown)?;
        if !declared.findings().is_empty() {
            return Err(format!("the project wall gave findings before any tampering: {:?}", declared.findings()));
        }
        tamper_node_facts(&scene.url).await?;
        let after = scene.walls.verify(scene.wall.writer(), &Publication::Nothing).await.map_err(shown)?;
        let table = SealTable::NodeFacts;
        // The founding act is commit 1, the declaration of the facts of the kind 2, the move to the kind 3, the declaration of the attribute 4 and the approval 5.
        if !after.findings().contains(&Finding::RowChanged { commit: 5, table }) {
            return Err(format!("the changed approval row of commit 5 is not named: {:?}", after.findings()));
        }
        if after.findings().iter().any(|finding| finding.at() != seal::verify::At::Commit(5)) {
            return Err(format!("a commit other than 4 is named: {:?}", after.findings()));
        }
        Ok(())
    })
}

/// Bar connected: the approval's node holds the act's own trigger, action and transaction, and its fact is read back under
/// a version of that node.
#[test]
fn connected_the_approval_node_holds_the_trigger_action_and_transaction_of_its_act() -> Result<(), String> {
    run(async {
        let scene = Scene::open().await?;
        let attribute = attribute::issue();
        let declaration = scene.declares(attribute, &both()).await?;
        applied(scene.wall.writer().apply(scene.deciding(Ask::from(declaration.approve(Decision::Approved).map_err(shown)?))?).await, "an approval")?;
        let facts: Vec<NodeFactRow<base::mark::Read>> = scene.rows().await?;
        let fact = facts.iter().find(|row| row.fact().attribute() == attribute && row.stance() == Stance::Assert).ok_or_else(|| String::from("no approval row"))?;
        let versions: Vec<NodeVersionRow<base::mark::Read>> = scene.rows().await?;
        let version = versions.iter().find(|row| row.node() == fact.node() && row.version() == fact.version()).ok_or_else(|| String::from("the approval's version is not a version of its node"))?;
        // The members of an act node are derived from the act (design.md section 3), read through the engine: the act node's own row
        // names the transaction that wrote the version.
        let act_nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = scene.rows().await?;
        let act_node = act_nodes.iter().find(|row| row.node() == fact.node() && row.transaction() == version.tx()).ok_or_else(|| String::from("the approval's node is no act node of the version's transaction"))?;
        let members = scene.walls.act_members(scene.wall.writer(), act_node.node()).await.map_err(shown)?;
        let holds = |wanted: fn(Member) -> bool| members.iter().any(|member| wanted(member.clone()));
        let (trigger, action, transaction) = (
            holds(|member| matches!(member, Member::Trigger(_))),
            holds(|member| matches!(member, Member::Action(_))),
            holds(|member| matches!(member, Member::Transaction(_))),
        );
        if trigger && action && transaction { Ok(()) } else { Err(format!("the node holds trigger {trigger}, action {action}, transaction {transaction}")) }
    })
}

/// Bar enforced (JG314): a start missing a fact its declaration requires is refused; an approval stated at the node does not
/// stand in for it. The record fact stated at the start is the good case.
#[test]
fn enforced_a_start_missing_a_required_fact_is_refused_jg314_beside_the_start_that_states_it() -> Result<(), String> {
    run(async {
        let attribute = attribute::issue();
        let scene = Scene::open_describing(&[(attribute, both().needing(base::fact::Need::Required))]).await?;
        let declaration = Scene::founded_declaration(attribute, &both().needing(base::fact::Need::Required))?;
        let approval = || declaration.approve(Decision::Approved).map_err(shown).map(Ask::from);
        refused(scene.wall.writer().apply(scene.deciding(approval()?)?).await, "JG314", "a start with only the approval at the node")?;
        let start = scene.starting()?.stating(FactAsk::new(attribute, FactValue::yes_no(true), Stance::Assert));
        let command = Command::new(scene.received()?, String::from("a start that states it"), Vec::new()).map_err(shown)?.stating(approval()?).starting(start);
        applied(scene.wall.writer().apply(command).await, "a start that states the required fact")
    })
}

/// The sealer whose key every wall of these tests is anchored to (`anchor`), and which signs the heads of the blocks a move carries
/// (`support::declared_by`).
fn sealer(wall: base::id::Uuid) -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// The anchor an engine resumes a wall against (design.md E5): no signed head is stored, so a wall opens as it was founded.
fn anchor() -> engine::walls::Anchor {
    // The key only: this sealer never signs, so any wall does.
    let key = sealer(base::id::Uuid::nil()).key();
    engine::walls::Anchor::new(std::sync::Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)
}

/// The strict side of the agent kind of the scene (JG1205): it describes its state and the name, and a declared attribute beside
/// them is refused in a start, which writes no unit, beside the start of what it describes.
#[test]
fn enforced_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_jg1205_and_writes_no_unit() -> Result<(), String> {
    run(async {
        let scene = Scene::open().await?;
        let stranger = attribute::issue();
        let _declared = scene.declares(stranger, &both()).await?;
        let count = || async { scene.walls.count::<record::start::Start<base::mark::Read>>(scene.wall.writer(), &Read::<record::start::Start<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown) };
        let good = Command::new(scene.received()?, String::from("a start of what the kind describes"), Vec::new()).map_err(shown)?.starting(scene.starting()?);
        applied(scene.wall.writer().apply(good).await, "a start of what the kind describes")?;
        let before = count().await?;
        let other = scene.starting()?.stating(FactAsk::new(stranger, FactValue::yes_no(true), Stance::Assert));
        let command = Command::new(scene.received()?, String::from("a start stating the stranger"), Vec::new()).map_err(shown)?.starting(other);
        refused(scene.wall.writer().apply(command).await, "JG1205", "a start stating an attribute its kind does not describe")?;
        let after = count().await?;
        if after == before { Ok(()) } else { Err(format!("{before} units then {after}: the refused start was written")) }
    })
}
