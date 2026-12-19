//! The origin proof and the row tags (design.md E1 and E4), through the engine's public typed path against a Postgres that
//! `DATABASE_URL` names; each test makes a database of its own on it. Each refusal stands beside its good case, so a refusal
//! cannot pass for the wrong reason. A test names its bar (core-rules.md): `enforced_` for the rules a bypass must not pass.

use unit::records::Stateful;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, StatedLimits};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use store::declaration::fact::FactDeclarationColumn;
use base::id::{self, Uuid};
use base::fact::{FactValue, Need};
use record::fact::Stance;
use base::id as attribute;
use base::text;
use store::stored::{Cell, Stored};
use trigger::claim::{Named, Signer};
use trigger::key::{KeyEndRow, KeyNamed, KeyRow, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;
use trigger::Row as TriggerRow;
use engine::bind::Param;
use engine::cause::Cause;
use engine::kind_rules::declaring::Declaring;
use engine::command::{ActFact, Command, Declare, DeclaringCommand, FactAsk, Founding, Starting};
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use sea_query::{Expr, PostgresQueryBuilder, Query};
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::{PgPoolOptions, Postgres};
use std::future::Future;
use std::sync::Arc;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

fn run<T>(future: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().map_err(shown)?;
    runtime.block_on(future)
}

/// The sealer whose key every wall of these tests is anchored to (`anchor`), and which signs the heads of the blocks a move carries
/// (`support::declared_by`).
fn sealer(wall: base::id::Uuid) -> sealer::signing::Sealer {
    sealer::signing::Sealer::for_wall(wall, [7_u8; 32])
}

/// The anchor an engine resumes a wall against: the store of signed heads and the sealer's key (design.md E5, section 11). The
/// store holds no head, so a wall opens as it was founded.
fn anchor() -> engine::walls::Anchor {
    // The key only: this sealer never signs, so any wall does.
    let key = sealer(base::id::Uuid::nil()).key();
    engine::walls::Anchor::new(Arc::new(sealer::store::MemoryHeads::signed_by(key)), key)
}

/// A database of its own, migrated, under an engine whose wall keys a key service of its own holds.
async fn fresh() -> Result<(Walls, String, Arc<dyn engine::keys::KeyService>), String> {
    let base = std::env::var("DATABASE_URL").map_err(|failure| format!("DATABASE_URL is not set: {failure}"))?;
    let (server, _database) = base.rsplit_once('/').ok_or_else(|| String::from("DATABASE_URL has no database name"))?;
    let url = format!("{server}/origin_{}", id::issue()).replace('-', "");
    Postgres::create_database(&url).await.map_err(shown)?;
    let keys = engine::keys::empty();
    let service: Arc<dyn engine::keys::KeyService> = keys.clone();
    let walls = Walls::connect(&url, 4, service, anchor()).await.map_err(shown)?;
    walls.migrate().await.map_err(shown)?;
    Ok((walls, url, keys))
}

/// The attribute the agent kind states its state by: a unit these tests start states it "active".
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a02);

/// One origin: its ids and the secret of its key. The secret stays here; the engine is given the public key only.
/// The secret of a helper agent's key.
const HELPER_SECRET: [u8; 32] = [0x77; 32];

struct Origin {
    origin: Uuid,
    key: Uuid,
    secret: [u8; 32],
    /// The first agent of the walls: the unit their founding act starts; every trigger of the origin names it.
    first: std::sync::Mutex<Option<(Uuid, Starting)>>,
    /// The project wall that declares the kinds the walls move to: the wall `founded` made for it, and until then an id no wall has.
    project: std::sync::Mutex<Uuid>,
    /// The agent the origin names before it has founded a wall: one of its own, no unit of any wall.
    unfounded: Uuid,
    action: Uuid,
    attribute: Uuid,
}

impl Origin {
    fn new(byte: u8) -> Self {
        Self { origin: id::issue(), key: id::issue(), secret: [byte; 32], first: std::sync::Mutex::new(None), project: std::sync::Mutex::new(id::issue()), unfounded: id::issue(), action: id::issue(), attribute: attribute::issue() }
    }

    /// The unit the founding act of the origin's wall starts as its first agent: every trigger of the origin names it.
    fn agent(&self) -> Result<Uuid, String> {
        match self.first.lock().map_err(shown)?.as_ref() {
            Some((_wall, first)) => Ok(first.unit()),
            None => Ok(self.unfounded),
        }
    }

    /// The project wall of the kinds this origin's walls move to.
    fn project(&self) -> Result<Uuid, String> {
        Ok(*self.project.lock().map_err(shown)?)
    }

    /// The version of the agent kind the founding act carries: its state, and the one attribute the commands state, not sensitive.
    fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, String> {
        let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|body| body.with(self.attribute, unit::records::Sensitivity::NotSensitive))
            .map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.project()?).declared("Agent", body).map_err(shown)?.1)
    }

    fn key_of(&self, key: Uuid, secret: &[u8]) -> Result<OriginKey, String> {
        let agent = self.agent()?;
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, secret).map_err(shown)
    }

    /// The origin's own private key.
    fn own(&self) -> Result<OriginKey, String> {
        self.key_of(self.key, &self.secret)
    }

    /// A key of the origin's id with another secret: what is signed with it is not the origin's.
    fn forged(&self) -> Result<OriginKey, String> {
        self.key_of(self.key, &[0xEE; 32])
    }

    /// The signer of `key` for a trigger of `wall`: it signs the hash of the command it is given.
    fn signed(&self, wall: Uuid, key: OriginKey) -> Result<Signer, String> {
        self.signed_under(wall, key, None)
    }

    /// The signer of `key` for a trigger of `wall` that carries the custom key `custom`, when one is given.
    fn signed_under(&self, wall: Uuid, key: OriginKey, custom: Option<&str>) -> Result<Signer, String> {
        let id = id::issue();
        let agent = self.agent()?;
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::stored(custom)).map_err(shown)
    }

    /// The fact that puts a unit in its agent kind's one state.
    fn active(&self) -> Result<FactAsk, String> {
        Ok(FactAsk::new(STATE, FactValue::text(text::parse("active").map_err(shown)?).map_err(shown)?, Stance::Assert))
    }

    /// The two declarations the founding act makes, each one its agent kind names: the attribute the later commands state and the
    /// agent state, so the one source of the declarations is here.
    fn declarations(&self) -> Result<[FactDeclaration; 2], String> {
        let limits = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
        let declaration = FactDeclaration::parse(&self.attribute.to_string(), &limits).map_err(shown)?;
        let state = FactDeclaration::parse(&STATE.to_string(), &limits).map_err(shown)?;
        Ok([declaration, state])
    }

    /// `founding`, declaring what `declarations` holds.
    fn declared_at(&self, founding: Founding) -> Result<Founding, String> {
        let [declaration, state] = self.declarations()?;
        Ok(founding.declaring(declaration).declaring(state))
    }

    /// The agent kind version as a project wall declares it, or as a wall moves to it carrying the project's declaring act sealed
    /// (`declaring`), with the declarations the founding act makes.
    fn carried(&self, declaring: Option<Declaring>) -> Result<engine::kind_rules::carried::Carried, String> {
        match declaring {
            None => engine::kind_rules::carried::Carried::declared(self.project()?, &self.agent_kind()?, &self.declarations()?),
            Some(sealed) => engine::kind_rules::carried::Carried::moved(self.project()?, &self.agent_kind()?, sealed, &self.declarations()?),
        }
        .map_err(shown)
    }

    /// The key `key` of the helper's secret naming `agent`, which signs for that agent.
    fn key_for(&self, agent: Uuid, key: Uuid) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, &HELPER_SECRET).map_err(shown)
    }

    /// A command signed by `key` as `agent` that starts one unit of the agent kind, as `acting` does for the first agent.
    fn acting_as(&self, agent: Uuid, wall: Uuid, key: OriginKey) -> Result<Command, String> {
        let id = id::issue();
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => self.action,
        };
        let name = FactValue::text(text::parse("a name").map_err(shown)?).map_err(shown)?;
        let starting =
            Starting::of_version(&self.agent_kind()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, name, Stance::Assert));
        Ok(Command::new(Signer::new(key, named, trigger::claim::Custom::Absent).map_err(shown)?, String::from("a helper's act"), Vec::new()).map_err(shown)?.starting(starting))
    }

    /// A second agent started in the wall by the first agent through the engine's typed path: it holds the grant to start units and a
    /// key of its own, so it writes beside the first agent. Its unit and its key's id are returned.
    async fn helped(&self, walls: &Walls, writer: &Writer) -> Result<(Uuid, Uuid), String> {
        let wall = writer.wall();
        let name = FactValue::text(text::parse("a helper").map_err(shown)?).map_err(shown)?;
        let helper = Starting::of_version(&self.agent_kind()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, name, Stance::Assert));
        let first = Command::new(self.signed(wall, self.own()?)?, String::from("starts a helper"), Vec::new()).map_err(shown)?.starting(helper.clone());
        applied(writer.apply(first).await, "the helper started")?;
        let grants: Vec<engine::grant::Row<base::mark::Read>> = walls.select(writer, &Read::<engine::grant::Row<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let granted = grants.into_iter().find(|row| row.operation() == action::operation::Operation::Start).ok_or_else(|| String::from("no grant node for Start"))?;
        let nodes: Vec<node::Header<base::mark::Read>> = walls.select(writer, &Read::<node::Header<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        let start = nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))?;
        let joined = Command::new(self.signed(wall, self.own()?)?, String::from("grants the helper Start"), Vec::new()).map_err(shown)?.joining(&helper, &start);
        applied(writer.apply(joined).await, "the helper is granted Start")?;
        let key = id::issue();
        let begun = Command::new(self.signed(wall, self.own()?)?, String::from("begins the helper's key"), Vec::new())
            .map_err(shown)?
            .beginning_key(self.key_for(helper.unit(), key)?.public());
        applied(writer.apply(begun).await, "the helper's key begun")?;
        Ok((helper.unit(), key))
    }

    /// A command signed by `key` that starts one unit.
    fn acting(&self, wall: Uuid, key: OriginKey) -> Result<Command, String> {
        let name = FactValue::text(text::parse("a name").map_err(shown)?).map_err(shown)?;
        let starting =
            Starting::of_version(&self.agent_kind()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, name, Stance::Assert));
        Ok(Command::new(self.signed(wall, key)?, String::from("an act"), Vec::new()).map_err(shown)?.starting(starting))
    }

    /// A command signed by `key` that calls no operation yet: a key act is added to it and is its one operation (design.md 4.2).
    fn bare(&self, wall: Uuid, key: OriginKey) -> Result<Command, String> {
        Command::new(self.signed(wall, key)?, String::from("a key act"), Vec::new()).map_err(shown)
    }

    /// A command of `signer` that starts one unit stating `name`.
    fn starting_as(&self, signer: Signer, reason: &str, name: &str) -> Result<Command, String> {
        let name = FactValue::text(text::parse(name).map_err(shown)?).map_err(shown)?;
        let starting = Starting::of_version(&self.agent_kind()?).map_err(shown)?.stating(self.active()?).stating(FactAsk::new(self.attribute, name, Stance::Assert));
        Ok(Command::new(signer, String::from(reason), Vec::new()).map_err(shown)?.starting(starting))
    }

    /// A wall of this origin: a project wall of its own declares the agent kind, and the wall's first key and its founding act, which
    /// moves to that kind carrying the project's founding act sealed and grants the first agent every operation, are written in one
    /// transaction, and nothing after it.
    async fn founded(&self, walls: &Walls) -> Result<Writer, String> {
        Ok(self.founded_in(walls).await?.0)
    }

    /// `founded`, and the founding transaction too.
    async fn founded_in(&self, walls: &Walls) -> Result<(Writer, Uuid), String> {
        let project = Self { attribute: self.attribute, ..Self::new(0x50) };
        let (declared, act) = project.opened(walls, None).await?;
        *self.project.lock().map_err(shown)? = declared.wall();
        let declaring = support::declared_by(walls, &declared, act, &sealer(declared.wall())).await?;
        self.opened(walls, Some(declaring)).await
    }

    /// A wall of this origin founded with its founding act, which declares the agent kind when `declaring` is none (the origin's wall
    /// is then its own project) and moves to it as the project declared it otherwise; the writer and the founding transaction.
    async fn opened(&self, walls: &Walls, declaring: Option<Declaring>) -> Result<(Writer, Uuid), String> {
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        let wall = foundation.wall();
        if declaring.is_none() {
            *self.project.lock().map_err(shown)? = wall;
        }
        let first = Starting::of_version(&self.agent_kind()?).map_err(shown)?;
        *self.first.lock().map_err(shown)? = Some((wall, first.clone()));
        let carried = self.carried(declaring)?;
        let mut founding = self.declared_at(Founding::new(self.signed(wall, self.own()?)?, String::from("founds the wall"), first, &carried).map_err(shown)?)?;
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let (writer, outcome) = walls.found(foundation, self.own()?.public(), Command::try_from(founding).map_err(shown)?).await.map_err(shown)?;
        let act = applied_act(Ok(outcome), "the founding act")?;
        Ok((writer, act))
    }
}

/// How many triggers the wall holds: what a command refused before it is written leaves unchanged.
async fn triggers_held(walls: &Walls, by: &Writer) -> Result<usize, String> {
    let select = &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?;
    Ok(walls.select::<TriggerRow<base::mark::Read>>(by, select).await.map_err(shown)?.len())
}

fn applied(got: Result<Outcome, Refusal>, what: &str) -> Result<(), String> {
    applied_act(got, what).map(|_act| ())
}

/// The outcome must be an applied command; the transaction that applied it is returned.
fn applied_act(got: Result<Outcome, Refusal>, what: &str) -> Result<Uuid, String> {
    match got {
        Ok(Outcome::Applied(done)) => Ok(done.transaction()),
        other => Err(format!("{what}: want Applied, got {other:?}")),
    }
}

fn unproven(got: Result<Outcome, Refusal>, why: TriggerRefusal, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Unproven(found)) if found == why => Ok(()),
        other => Err(format!("{what}: want Unproven({why:?}, {}), got {other:?}", why.code())),
    }
}

/// Change a stored row outside the engine, as a superuser would: the statement is built by sea-query.
async fn tamper(url: &str, statement: &mut sea_query::UpdateStatement) -> Result<(), String> {
    let (sql, values) = statement.build(PostgresQueryBuilder);
    let pool = PgPoolOptions::new().max_connections(1).connect(url).await.map_err(shown)?;
    let mut query = sqlx::query(&sql);
    for value in values.0 {
        query = Param::of(value).map_err(shown)?.bind(query);
    }
    let done = query.execute(&pool).await.map_err(shown)?;
    if done.rows_affected() == 0 { Err(String::from("the tampering touched no row")) } else { Ok(()) }
}

async fn key_rows(walls: &Walls, by: &Writer) -> Result<Vec<KeyRow<base::mark::Read>>, String> {
    let select = &Read::<KeyRow<base::mark::Read>>::of().map_err(shown)?;
    walls.select::<KeyRow<base::mark::Read>>(by, select).await.map_err(shown)
}

#[test]
fn enforced_a_trigger_signed_by_a_key_not_the_origins_is_refused_beside_its_good_case() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        applied(writer.apply(origin.acting(writer.wall(), origin.own()?)?).await, "a trigger signed by the origin's key")?;
        unproven(
            writer.apply(origin.acting(writer.wall(), origin.forged()?)?).await,
            TriggerRefusal::ProofDoesNotMatch,
            "a signature made with another private key under the origin's key id",
        )?;
        let unknown = origin.key_of(id::issue(), &origin.secret)?;
        unproven(writer.apply(origin.acting(writer.wall(), unknown)?).await, TriggerRefusal::KeyUnknown, "a key id the record holds no key of")?;
        let stranger = Origin::new(9);
        let theirs = stranger.own()?;
        unproven(writer.apply(stranger.acting(writer.wall(), theirs)?).await, TriggerRefusal::KeyUnknown, "another origin's key, not held by this wall")
    })
}

#[test]
fn enforced_a_trigger_signed_over_one_payload_cannot_carry_a_command_that_does_something_else() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        let wall = writer.wall();
        // The origin signs the hash of the whole command: the trigger it sent, over this command.
        let command = origin.starting_as(origin.signed(wall, origin.own()?)?, "an act", "a name")?;
        let sent = command.signed().map_err(shown)?;
        let held = triggers_held(&walls, &writer).await?;
        // Each of these is the same command with one thing more or other, under the trigger signed over the first: the writer
        // rebuilds the hash from what it is asked to run and refuses every one, as a trigger that is not proven, writing nothing.
        let extra = Starting::of_version(&origin.agent_kind()?).map_err(shown)?;
        let stated = FactValue::text(text::parse("something else").map_err(shown)?).map_err(shown)?;
        let others = [
            ("one more unit started", command.clone().starting(extra).delivered(sent.clone())),
            ("a fact stated of the action", command.clone().action_stating(ActFact::new(origin.attribute, stated.clone())).delivered(sent.clone())),
            ("a fact stated of the trigger", command.clone().trigger_stating(ActFact::new(origin.attribute, stated.clone())).delivered(sent.clone())),
            ("a fact stated of the transaction", command.clone().transaction_stating(ActFact::new(origin.attribute, stated)).delivered(sent.clone())),
            ("a command built again from its reason", origin.starting_as(origin.signed(wall, origin.own()?)?, "an act", "a name")?.delivered(sent.clone())),
        ];
        for (what, other) in others {
            unproven(writer.apply(other).await, TriggerRefusal::CommandHashMismatch, what)?;
        }
        if triggers_held(&walls, &writer).await? != held {
            return Err(String::from("a command refused for its hash wrote a trigger"));
        }
        // Beside the refusals: the command the trigger was signed over, carried by that trigger as it was sent, is run.
        applied(writer.apply(command.delivered(sent)).await, "the command the trigger was signed over")?;
        if Some(triggers_held(&walls, &writer).await?) != held.checked_add(1) {
            return Err(String::from("the command that matches its trigger wrote no trigger"));
        }
        Ok(())
    })
}

#[test]
fn enforced_one_trigger_carried_by_two_different_commands_is_not_answered_as_one_command() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        let wall = writer.wall();
        let custom = format!("once-{}", id::issue());
        let first = origin.starting_as(origin.signed_under(wall, origin.own()?, Some(custom.as_str()))?, "an act", "a name")?;
        let sent = first.signed().map_err(shown)?;
        let recorded = match writer.apply(first.clone()).await {
            Ok(Outcome::Applied(done)) => done,
            other => return Err(format!("the first command: want Applied, got {other:?}")),
        };
        let held = triggers_held(&walls, &writer).await?;
        // The same command again returns its recorded outcome and writes nothing.
        match writer.apply(first.clone()).await {
            Ok(Outcome::Applied(again)) if again == recorded => {}
            other => return Err(format!("the same command again: want its recorded outcome {recorded:?}, got {other:?}")),
        }
        // Another command under the same trigger is not answered with that outcome: its hash is not the one signed.
        let another = origin.starting_as(origin.signed(wall, origin.own()?)?, "another act", "another name")?.delivered(sent);
        unproven(writer.apply(another).await, TriggerRefusal::CommandHashMismatch, "a different command under the same trigger")?;
        // Another command under the same custom key, signed in its own right, is a recorded refusal of its own.
        let rival = origin.starting_as(origin.signed_under(wall, origin.own()?, Some(custom.as_str()))?, "a rival act", "a rival name")?;
        match writer.apply(rival).await {
            Ok(Outcome::Refused(done)) if done.cause() == Cause::Trigger(TriggerRefusal::CustomKeyUsedForAnotherAsk) => {}
            other => return Err(format!("another command under the same key: want Refused(JG413), got {other:?}")),
        }
        // Nothing but the refusal's own trigger was written by the three.
        if Some(triggers_held(&walls, &writer).await?) != held.checked_add(1) {
            return Err(String::from("the repeat or the mismatched command wrote a trigger"));
        }
        Ok(())
    })
}

#[test]
fn enforced_a_trigger_signed_by_an_ended_key_is_refused_and_the_acts_it_proved_stay_valid() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        applied(writer.apply(origin.acting(writer.wall(), origin.own()?)?).await, "an act before the key ends")?;
        let before = walls.select::<TriggerRow<base::mark::Read>>(&writer, &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        // A second key of the origin begins; the first one ends by a later row that names it.
        let second = origin.key_of(id::issue(), &[0x33; 32])?;
        let begins = origin.bare(writer.wall(), origin.own()?)?.beginning_key(second.public());
        applied(writer.apply(begins).await, "the act that begins the second key")?;
        let ends = origin.bare(writer.wall(), origin.own()?)?.ending_key(origin.key);
        applied(writer.apply(ends).await, "the act that ends the first key")?;
        unproven(writer.apply(origin.acting(writer.wall(), origin.own()?)?).await, TriggerRefusal::KeyEnded, "the ended key")?;
        applied(writer.apply(origin.acting(writer.wall(), second)?).await, "the origin's second key")?;
        // The ended key's earlier act is still in the record, and its row still holds its tag.
        let after = walls.select::<TriggerRow<base::mark::Read>>(&writer, &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?;
        // Each act the first key proved is still there by its id, and the only new triggers are the acts that followed: the act that
        // begins the second key, the act that ends the first and the second key's own act (a key act is an act and carries a
        // trigger, design.md section 2); the refused one wrote nothing.
        let kept: Vec<Uuid> = after.iter().map(TriggerRow::id).collect();
        if let Some(lost) = before.iter().map(TriggerRow::id).find(|id| !kept.contains(id)) {
            return Err(format!("the act of trigger {lost}, proved before the key ended, did not stay"));
        }
        let new = after.iter().filter(|row| !before.iter().any(|old| old.id() == row.id())).count();
        if new != 3 {
            return Err(format!("the triggers after the first key's acts: want the 3 acts that followed them, found {new}"));
        }
        // The end is a later row: the key's own row is untouched and the end row names it.
        let ends = walls
            .select::<KeyEndRow<base::mark::Read>>(&writer, &Read::<KeyEndRow<base::mark::Read>>::of().map_err(shown)?)
            .await
            .map_err(shown)?;
        if ends.len() == 1 && ends.iter().all(|end| end.key() == origin.key) && key_rows(&walls, &writer).await?.len() == 2 {
            Ok(())
        } else {
            Err(format!("the end of a key is not one row that names it: {ends:?}"))
        }
    })
}

#[test]
fn enforced_the_store_holds_no_private_key() -> Result<(), String> {
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(0x5A);
        let writer = origin.founded(&walls).await?;
        applied(writer.apply(origin.acting(writer.wall(), origin.own()?)?).await, "an act")?;
        let rows = key_rows(&walls, &writer).await?;
        let public = origin.own()?.public();
        let [row] = rows.as_slice() else {
            return Err(format!("the wall holds {} key rows, not one", rows.len()));
        };
        if row.public().bytes() != public.bytes() {
            return Err(String::from("the key row does not hold the origin's public key"));
        }
        // Every cell of the row is public: no cell holds the secret's bytes, and the one bytes cell is 32 bytes of the public key.
        for cell in row.cells().map_err(shown)? {
            match cell {
                Cell::Bytes(bytes) if bytes == origin.secret.to_vec() => return Err(String::from("a key row holds the private key")),
                Cell::Bytes(bytes) if bytes != public.bytes().to_vec() => return Err(String::from("a key row holds bytes that are not the public key")),
                Cell::Id(_) | Cell::Time(_) | Cell::Int(_) | Cell::Flag(_) | Cell::Text(_) | Cell::Bytes(_) | Cell::Leaf(_) | Cell::Absent(_) => {}
            }
        }
        // The trigger rows hold a signature, never the secret.
        let triggers = walls
            .select::<TriggerRow<base::mark::Read>>(&writer, &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?)
            .await
            .map_err(shown)?;
        for trigger in &triggers {
            for cell in trigger.cells().map_err(shown)? {
                if let Cell::Bytes(bytes) = cell
                    && bytes.windows(32).any(|window| window == origin.secret)
                {
                    return Err(String::from("a trigger row holds the private key"));
                }
            }
        }
        Ok(())
    })
}

#[test]
fn enforced_a_row_changed_around_the_engine_fails_its_tag_and_stops_the_walls_writes() -> Result<(), String> {
    run(async {
        let (walls, url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let (writer, founding) = origin.founded_in(&walls).await?;
        applied(writer.apply(origin.acting(writer.wall(), origin.own()?)?).await, "an act before the change")?;
        // Beside the refusal: rows nobody changed are read, and a write that reads them goes through. The writer decides from memory
        // (design.md section 8), so the rows it reads in a write are the declarations the write states a fact under; one of them is
        // changed around the engine.
        // A second agent of the wall, started before the change through the typed path: the audit holds out the founding agent only,
        // so this one keeps writing (the key rows are the first agent's and the helper's).
        let (helper, helpers_key) = origin.helped(&walls, &writer).await?;
        applied(writer.apply(origin.acting_as(helper, writer.wall(), origin.key_for(helper, helpers_key)?)?).await, "a helper's write before the change")?;
        if key_rows(&walls, &writer).await?.len() != 2 {
            return Err(String::from("the untouched key rows were not read back"));
        }
        let declarations = &Read::<FactDeclarationRow<base::mark::Read>>::of().map_err(shown)?;
        // The wall declares two attributes, the agent state and the one the commands state.
        if walls.select::<FactDeclarationRow<base::mark::Read>>(&writer, declarations).await.map_err(shown)?.len() != 2 {
            return Err(String::from("the untouched declaration row was not read back"));
        }
        let mut change = Query::update();
        let _table = change.table(FactDeclarationColumn::Table).value(FactDeclarationColumn::Required, Expr::val(Cell::Int(Need::Required.number()).value()));
        tamper(&url, &mut change).await?;
        match walls.select::<FactDeclarationRow<base::mark::Read>>(&writer, declarations).await {
            Err(Refusal::RowTagFailed) => {}
            other => return Err(format!("a read of a changed row: want RowTagFailed, got {other:?}")),
        }
        // The writer decides from memory and does not re-read tags (founder-rulings.md#hash-and-seal, 2026-11-13 "B": a row changed
        // after the writer loaded its memory is caught at the next audit, reload or seal verification, and from then on it is never
        // used; "ok. B.": the rest of the wall keeps writing). The audit comes first: a declaration row is sealed as a row of the transaction that
        // made it, the wall's founding transaction, which started the first agent (design.md:161, :60), so it holds out exactly that unit.
        let audited = writer.restore().await.map_err(shown)?;
        let first = origin.agent()?;
        match audited.as_slice() {
            [held] if held.unit() == first && held.act() == founding && *held.why() == engine::sealing::held::Why::TagFailed => {}
            other => return Err(format!("the audit of a changed declaration row: want only the first agent {first} held out as TagFailed by the founding transaction {founding}, got {other:?}")),
        }
        // From then on the changed declaration is not used: a write of a unit the audit does not hold out (the helper's) that states a
        // fact under it is refused and recorded, each time.
        for attempt in ["the first write after the audit", "the second write after the audit"] {
            match writer.apply(origin.acting_as(helper, writer.wall(), origin.key_for(helper, helpers_key)?)?).await {
                Ok(Outcome::Refused(done)) if done.cause() == Cause::Declaration(DeclarationRefusal::AttributeNotDeclared) => {}
                // The second is the same agent's same refusal: its repeat row (Decided 2026-11-14b, A and B).
                Ok(Outcome::Repeated(done)) if done.cause() == Cause::Declaration(DeclarationRefusal::AttributeNotDeclared) => {}
                other => return Err(format!("{attempt}: want Refused(AttributeNotDeclared) or its repeat, the changed row never used, got {other:?}")),
            }
        }
        // Reads of rows that hold their tag continue.
        let triggers = walls
            .select::<TriggerRow<base::mark::Read>>(&writer, &Read::<TriggerRow<'static, base::mark::Read>>::of().map_err(shown)?)
            .await
            .map_err(shown)?;
        if triggers.is_empty() { Err(String::from("the wall's untouched rows could not be read after the stop")) } else { Ok(()) }
    })
}

#[test]
fn enforced_an_engine_with_no_wall_key_cannot_write_or_use_the_rows() -> Result<(), String> {
    run(async {
        let (walls, url, keys) = fresh().await?;
        let origin = Origin::new(7);
        let opened = origin.founded(&walls).await?;
        let by = {
            let select = &Read::<transaction::Header<engine::cause::Cause, base::mark::Read>>::of().map_err(shown)?;
            let headers: Vec<transaction::Header<engine::cause::Cause, base::mark::Read>> = walls.select(&opened, select).await.map_err(shown)?;
            headers.into_iter().next().ok_or_else(|| String::from("no recorded transaction"))?
        };
        // Beside the refusal: an engine over the same database and the same key service opens the wall.
        let service: Arc<dyn engine::keys::KeyService> = keys.clone();
        let with_key = Walls::connect(&url, 2, service, anchor()).await.map_err(shown)?;
        let reopened = with_key.open(&by, Clock::System).await.map_err(shown)?;
        applied(reopened.apply(origin.acting(by.wall(), origin.own()?)?).await, "a write of the engine that holds the wall key")?;
        // An engine whose key service holds no key for the wall cannot open it, so it cannot write, and cannot use its rows.
        let none: Arc<dyn engine::keys::KeyService> = engine::keys::empty();
        let without = Walls::connect(&url, 2, none, anchor()).await.map_err(shown)?;
        match without.open(&by, Clock::System).await {
            Err(Refusal::WallKeyUnavailable) => {}
            other => return Err(format!("a wall opened with no wall key: want WallKeyUnavailable, got {other:?}")),
        }
        match without.select::<KeyRow<base::mark::Read>>(&opened, &Read::<KeyRow<base::mark::Read>>::of().map_err(shown)?).await {
            Err(Refusal::WallKeyUnavailable) => {}
            other => return Err(format!("rows read with no wall key: want WallKeyUnavailable, got {other:?}")),
        }
        Ok(())
    })
}

#[test]
fn enforced_a_start_stating_an_attribute_its_kind_does_not_describe_is_refused_and_writes_no_unit_beside_the_one_that_does() -> Result<(), String> {
    // The strict side of the origin's agent kind (JG1205): it describes its state and the one attribute the commands state, and a
    // declared attribute beside them is refused in a start, which writes no unit row.
    run(async {
        let (walls, _url, _keys) = fresh().await?;
        let origin = Origin::new(7);
        let writer = origin.founded(&walls).await?;
        let wall = writer.wall();
        let stranger = attribute::issue();
        let limits = StatedLimits::text(0, 1_048_576, engine::declaration::format::every());
        let declaration = FactDeclaration::parse(&stranger.to_string(), &limits).map_err(shown)?;
        applied(writer.apply(DeclaringCommand::new(origin.signed(wall, origin.own()?)?, String::from("declares a stranger")).map_err(shown)?.declaring(Declare::Fact(declaration))).await, "the stranger declared")?;
        applied(writer.apply(origin.acting(wall, origin.own()?)?).await, "the good case: a start stating what the kind describes")?;
        let units = |rows: Vec<record::start::Start<base::mark::Read>>| rows.len();
        let before = units(walls.select(&writer, &Read::<record::start::Start<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?);
        let value = FactValue::text(text::parse("a stranger").map_err(shown)?).map_err(shown)?;
        let other = Starting::of_version(&origin.agent_kind()?).map_err(shown)?.stating(origin.active()?).stating(FactAsk::new(stranger, value, Stance::Assert));
        let command = Command::new(origin.signed(wall, origin.own()?)?, String::from("a start stating the stranger"), Vec::new()).map_err(shown)?.starting(other);
        let cause = Cause::Kind(engine::kind_rules::refusal::Rule::Unit(unit::refusal::Refusal::AttributeNotInKind));
        match writer.apply(command).await {
            Ok(Outcome::Refused(done)) if done.cause() == cause => {}
            other => return Err(format!("a start stating an attribute its kind does not describe: want Refused({cause:?}), got {other:?}")),
        }
        let after = units(walls.select(&writer, &Read::<record::start::Start<base::mark::Read>>::of().map_err(shown)?).await.map_err(shown)?);
        if after == before { Ok(()) } else { Err(format!("{after} unit rows after the refused start, not {before}: it wrote a unit")) }
    })
}
