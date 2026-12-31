//! The earlier build (docs/engine-architecture.md:87, "the previous engine keeps working on the new schema"; core-rules.md bar 12): a
//! database a later build moved by one more step is started by this build, which does not hold that step. Each check runs on a real
//! Postgres (`DATABASE_URL`, a database of its own, `support::database`), through the engine's own migrators, and returns
//! `Result<(), Failure>` (no assert macro, clippy.toml).

use engine::keys::KeyStore;
use engine::refusal::Refusal;
use engine::{migrate::{Compat, migrator_of}, schema::{Number, Past, Step}};
use engine::seeds;
use engine::walls::Walls;
use fixture::{outside_count, run, unsigned};
use sea_query::{Alias, ColumnDef, ForeignKey, Iden, PostgresQueryBuilder, Table};
use sqlx::PgPool;
use sqlx::migrate::{Migration, Migrator};
use support::database::Database;
use support::failure::Failure;

/// The tables and the column of the steps these checks add beyond this build's.
#[derive(Debug, Clone)]
enum Added {
    First,
    Second,
    Missing,
    Id,
}

impl Iden for Added {
    fn unquoted(&self) -> &str {
        match self {
            Self::First => "added_first",
            Self::Second => "added_second",
            Self::Missing => "added_missing",
            Self::Id => "id",
        }
    }
}

/// The statement of a step that makes `table`.
fn made(table: Added) -> String {
    let mut create = Table::create();
    let _table = create.table(table).col(ColumnDef::new(Added::Id).big_integer().not_null().primary_key());
    create.build(PostgresQueryBuilder)
}

/// The statement of a step that cannot run: its table names a table no step made.
fn refused() -> String {
    let mut create = Table::create();
    let _table = create
        .table(Added::Second)
        .col(ColumnDef::new(Added::Id).big_integer().not_null().primary_key())
        .foreign_key(ForeignKey::create().from(Added::Second, Added::Id).to(Added::Missing, Added::Id));
    create.build(PostgresQueryBuilder)
}

/// A step a later build adds, numbered after this build's last, stating Compatible.
fn added(number: i64, description: &'static str, sql: String) -> Migration {
    Compat::Compatible.recorded_from(number, description, sql, Step::VerdictColumn.number())
}

/// The engine's migrator of `steps`, refusing a step the database holds and `steps` does not.
fn strict(steps: Vec<Migration>) -> Migrator {
    let mut migrator = migrator_of(steps);
    let _strict = migrator.set_ignore_missing(false);
    migrator
}

/// The migrator of a later build: every step of this build, then `extra`.
fn later(extra: Vec<Migration>) -> Migrator {
    strict(Step::migrations().into_iter().chain(extra).collect())
}

/// An engine over the database at `url`.
async fn engine_at(url: &str) -> Result<Walls, Failure> {
    Ok(Walls::connect(url, 2, engine::keys::empty(), unsigned()).await?)
}

/// How many steps the database at `url` has recorded.
async fn recorded_steps(url: &str) -> Result<i64, Failure> {
    outside_count(url, Alias::new("_sqlx_migrations")).await
}

/// How many steps this build holds.
fn held() -> Result<i64, Failure> {
    Ok(i64::try_from(Step::each().count())?)
}

/// The number of a later build's step `after` places past this build's last step, as `Step::migrations()` gives it (as
/// `crates/store/tests/keyed_indexes.rs` numbers its steps), so a step this build adds never collides with a simulated one.
fn past_last(after: i64) -> Result<i64, Failure> {
    let last = Step::migrations().iter().map(|migration| migration.version).max().ok_or_else(|| Failure::missing("schema step", "this build"))?;
    last.checked_add(after).ok_or(Failure::overflow("a later build's step number past the last step"))
}

#[test]
fn compatibility_a_step_this_build_does_not_hold_is_worked_beside() -> Result<(), Failure> {
    let database = Database::create("earlier_added")?;
    run(async {
        let url = database.url();
        engine_at(url).await?.apply(&later(vec![added(past_last(1)?, "added first", made(Added::First))])).await?;
        let before = recorded_steps(url).await?;
        engine_at(url).await?.migrate().await.map_err(|refusal| Failure::from(refusal).within("this build, on a database one step ahead"))?;
        let after = recorded_steps(url).await?;
        if before != held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))? || after != before {
            return Err(Failure::unequal("the steps recorded before and after, the database being one ahead of this build's", &held()?, &(before, after)));
        }
        Ok(())
    })
}

#[test]
fn compatibility_a_step_edited_in_place_is_still_refused() -> Result<(), Failure> {
    let database = Database::create("earlier_edited")?;
    run(async {
        let (url, first) = (database.url(), past_last(1)?);
        engine_at(url).await?.apply(&later(vec![added(first, "added first", made(Added::First))])).await?;
        match engine_at(url).await?.apply(&later(vec![added(first, "added first", made(Added::Second))])).await {
            Err(Refusal::MigrationMismatch(number)) if number == first => Ok(()),
            other => Err(Failure::unrefused(&Refusal::MigrationMismatch(first), &other).within("a step edited after it was applied")),
        }
    })
}

#[test]
fn compatibility_a_database_stopped_halfway_is_opened_by_the_earlier_build() -> Result<(), Failure> {
    let (stopped_at, half_way) = (Database::create("earlier_stopped")?, Database::create("earlier_half")?);
    run(async {
        // The later build's first step past this build's last applied; its second refused by the database, so its transaction left
        // nothing.
        let (url, first) = (stopped_at.url(), past_last(1)?);
        let stopped = later(vec![added(first, "added first", made(Added::First)), added(past_last(2)?, "added second", refused())]);
        match engine_at(url).await?.apply(&stopped).await {
            Err(Refusal::DatabaseOther(_state)) => {}
            other => return Err(Failure::unequal("a step the database refuses, by the database's own refusal", "DatabaseOther", &other)),
        }
        let (left, wanted) = (recorded_steps(url).await?, held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))?);
        if left != wanted {
            return Err(Failure::unequal("the steps the stopped run left, exactly those before the refused one", &wanted, &left));
        }
        engine_at(url).await?.migrate().await.map_err(|refusal| Failure::from(refusal).within(&("this build, on a database stopped after the step", first)))?;
        // A database stopped inside this build's own steps is finished by it.
        let url = half_way.url();
        let first: Vec<Migration> = Step::migrations().into_iter().take(20).collect();
        let partial = strict(first);
        engine_at(url).await?.apply(&partial).await?;
        engine_at(url).await?.migrate().await?;
        let finished = recorded_steps(url).await?;
        if finished == held()? { Ok(()) } else { Err(Failure::unequal("the steps of a database stopped at step 20, finished by this build", &held()?, &finished)) }
    })
}

#[test]
fn compatibility_two_builds_starting_on_one_database_at_once_leave_it_whole() -> Result<(), Failure> {
    let first = past_last(1)?;
    for round in 0_i32..8_i32 {
        let database = Database::create(&format!("earlier_race{round}"))?;
        // Each build is a thread of its own with its own runtime and its own connections, as two processes would be.
        let (own, other) = (database.url().to_owned(), database.url().to_owned());
        let later_one = std::thread::spawn(move || {
            run(async move { Ok(engine_at(&own).await?.apply(&later(vec![added(first, "added first", made(Added::First))])).await) })
        });
        let earlier_one = std::thread::spawn(move || run(async move { Ok(engine_at(&other).await?.migrate().await) }));
        let later_got = later_one.join().map_err(|_panicked| Failure::unequal("the end of the later build's thread", "its result", "a panic"))??;
        let earlier_got = earlier_one.join().map_err(|_panicked| Failure::unequal("the end of the earlier build's thread", "its result", "a panic"))??;
        later_got.map_err(|refusal| Failure::from(refusal).within("the later build, started beside the earlier"))?;
        earlier_got.map_err(|refusal| Failure::from(refusal).within("the earlier build, started beside the later"))?;
        let recorded = run(recorded_steps(database.url()))?;
        if recorded != held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))? {
            return Err(Failure::unequal("the steps recorded after both started", &held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))?, &recorded));
        }
    }
    Ok(())
}

/// The released steps of the three step lists with the checksum each is recorded under: the database each belongs to, the step's
/// number and its checksum in hex, read from the step lists as they are built now. Held by
/// `released_steps_are_held_as_they_were_released`.
fn recorded_now() -> Vec<(&'static str, i64, String)> {
    let mut now = Vec::new();
    for (database, migrations) in [("record", Step::migrations()), ("keys", KeyStore::migrations()), ("secrets", seeds::migrations())] {
        for migration in &migrations {
            now.push((database, migration.version, migration.checksum.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().concat()));
        }
    }
    now
}

/// A step the later build adds that removes or tightens something, marked breaking; `from` is that build's verdict column step.
fn breaking(number: i64, description: &'static str, sql: String, from: i64) -> Migration {
    Compat::Breaking.recorded_from(number, description, sql, from)
}

#[test]
fn compatibility_a_breaking_step_refuses_the_earlier_build_before_it_touches_a_row() -> Result<(), Failure> {
    let database = Database::create("earlier_breaking")?;
    run(async {
        let (url, first) = (database.url(), past_last(1)?);
        // A later build that holds every step of this build's and its own breaking step past this build's last.
        let moved: Vec<Migration> = Step::migrations().into_iter().chain([breaking(first, "added first", made(Added::First), Step::VerdictColumn.number())]).collect();
        let stopped = strict(moved);
        engine_at(url).await?.apply(&stopped).await?;
        match engine_at(url).await?.migrate().await {
            Err(Refusal::MigrationBreaking(number)) if number == first => {}
            other => return Err(Failure::unrefused(&Refusal::MigrationBreaking(first), &other).within("this build on a database holding a breaking step it lacks")),
        }
        let wanted = held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))?;
        let left = recorded_steps(url).await?;
        if left != wanted {
            return Err(Failure::unequal("the steps recorded once the build was refused, none of its own", &wanted, &left));
        }
        // The later build, which holds the breaking step, runs on it with no step left to finish.
        engine_at(url).await?.apply(&later(vec![breaking(first, "added first", made(Added::First), Step::VerdictColumn.number())])).await?;
        let finished = recorded_steps(url).await?;
        if finished == wanted { Ok(()) } else { Err(Failure::unequal("the steps recorded by the build that holds the breaking step", &wanted, &finished)) }
    })
}

#[test]
fn compatibility_a_breaking_step_beside_a_compatible_one_is_found() -> Result<(), Failure> {
    let database = Database::create("earlier_second")?;
    run(async {
        let (url, first, second) = (database.url(), past_last(1)?, past_last(2)?);
        let migrator = later(vec![added(first, "added first", made(Added::First)), breaking(second, "added second", made(Added::Second), Step::VerdictColumn.number())]);
        engine_at(url).await?.apply(&migrator).await?;
        match engine_at(url).await?.migrate().await {
            Err(Refusal::MigrationBreaking(number)) if number == second => Ok(()),
            other => Err(Failure::unrefused(&Refusal::MigrationBreaking(second), &other).within(&("a compatible step then a breaking step", first, second))),
        }
    })
}

#[test]
fn compatibility_two_builds_starting_at_once_on_a_breaking_step_never_run_the_earlier_beside_it() -> Result<(), Failure> {
    let (mut refused_rounds, mut ran_rounds) = (0_u32, 0_u32);
    let first = past_last(1)?;
    for round in 0_i32..8_i32 {
        let database = Database::create(&format!("earlier_breaking_race{round}"))?;
        let (own, other) = (database.url().to_owned(), database.url().to_owned());
        let later_one = std::thread::spawn(move || {
            run(async move { Ok(engine_at(&own).await?.apply(&later(vec![breaking(first, "added first", made(Added::First), Step::VerdictColumn.number())])).await) })
        });
        let earlier_one = std::thread::spawn(move || run(async move { Ok(engine_at(&other).await?.migrate().await) }));
        let later_got = later_one.join().map_err(|_panicked| Failure::unequal("the end of the later build's thread", "its result", "a panic"))??;
        let earlier_got = earlier_one.join().map_err(|_panicked| Failure::unequal("the end of the earlier build's thread", "its result", "a panic"))??;
        later_got.map_err(|refusal| Failure::from(refusal).within("the later build, started beside the earlier"))?;
        match earlier_got {
            Ok(()) => ran_rounds = ran_rounds.checked_add(1).ok_or(Failure::overflow("a count of steps"))?,
            Err(Refusal::MigrationBreaking(number)) if number == first => refused_rounds = refused_rounds.checked_add(1).ok_or(Failure::overflow("a count of steps"))?,
            Err(other) => return Err(Failure::unrefused(&Refusal::MigrationBreaking(first), &other).within("the earlier build, started beside the later, neither started nor so refused")),
        }
        let recorded = run(recorded_steps(database.url()))?;
        if recorded != held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))? {
            return Err(Failure::unequal("the steps recorded after both started", &held()?.checked_add(1).ok_or(Failure::overflow("a count of steps"))?, &recorded));
        }
        // Whichever started first, the earlier build started after the breaking step is refused and started before it is whole.
        let again = run(async { Ok(engine_at(database.url()).await?.migrate().await) })?;
        match again {
            Err(Refusal::MigrationBreaking(number)) if number == first => {}
            other => return Err(Failure::unrefused(&Refusal::MigrationBreaking(first), &other).within("this build, started once the breaking step is in")),
        }
    }
    if refused_rounds.checked_add(ran_rounds) == Some(8) { Ok(()) } else { Err(Failure::unequal("the rounds refused and run, eight in all", &8, &(refused_rounds, ran_rounds))) }
}

#[test]
fn compatibility_the_key_service_refuses_a_breaking_step_it_lacks_before_it_touches_a_row() -> Result<(), Failure> {
    let database = Database::create("earlier_keys")?;
    run(async {
        let url = database.url();
        let moved: Vec<Migration> = KeyStore::migrations().into_iter().take(4).chain([breaking(5, "added first", made(Added::First), 4)]).collect();
        let pool = PgPool::connect(url).await?;
        strict(moved).run(&pool).await?;
        match KeyStore::connect(url, 2).await?.migrate().await {
            Err(Refusal::MigrationBreaking(5)) => {}
            other => return Err(Failure::unrefused(&Refusal::MigrationBreaking(5), &other).within("the key service on a database holding a breaking step it lacks")),
        }
        let left = recorded_steps(url).await?;
        if left == 5 { Ok(()) } else { Err(Failure::unequal("the steps recorded once the key service was refused, none of its own", &5_i32, &left)) }
    })
}

#[test]
fn compatibility_the_secrets_database_refuses_a_breaking_step_it_lacks_before_it_touches_a_row() -> Result<(), Failure> {
    let database = Database::create("earlier_secrets")?;
    run(async {
        let url = database.url();
        let moved: Vec<Migration> = seeds::migrations().into_iter().take(6).chain([breaking(7, "added first", made(Added::First), 6)]).collect();
        let pool = PgPool::connect(url).await?;
        strict(moved).run(&pool).await?;
        match seeds::migrate(&pool).await {
            Err(Refusal::MigrationBreaking(7)) => {}
            other => return Err(Failure::unrefused(&Refusal::MigrationBreaking(7), &other).within("the secrets database holding a breaking step it lacks")),
        }
        let left = recorded_steps(url).await?;
        if left == 7 { Ok(()) } else { Err(Failure::unequal("the steps recorded once the secrets migrator was refused, none of its own", &7_i32, &left)) }
    })
}

/// Every step released, with the checksum its statement is recorded under. A released step is never edited: a build that holds an
/// edited step is refused by every database that applied the old one (`MigrationMismatch`), so an edit in place fails here first.
/// A new step is added to this list in the commit that adds the step, with the checksum the failure below prints; no line of it is
/// ever changed. (The steps of `tests/bars/schema.rs` hold the numbers and names; only this list holds the statements.)
const RELEASED: [(&str, i64, &str); 62] = [
    ("record", 1, "9187957fc23073613f7a00b1292a25948323c7809fa0b8849814ef48441e6ccdda8fd9b789bf8caab92b4dbcf8194155"),
    ("record", 2, "8dfb9fe96cfa08201b0e16cf43088b8d0347902a20677dd3f7aa327c1f61e59ef0572fb3814de511c3679c2d666cc1fd"),
    ("record", 3, "987e642a0fd75a1535741575684269b0a2e060e4b766be90554be39b2ed1cce7ab1548d2630065481407609928d35921"),
    ("record", 4, "416852104091fa5f10e63fbb58c096e25294b78a0f591dcad8664f06185b367dc80424ec2dd0dd8b10ac477d1f935ff3"),
    ("record", 5, "47ad2ea41a2dba59750b4a99b622ffaedd4bc7cea8453eeffc152c2f7a2551375b123b1f2b918296387a14de834af3f9"),
    ("record", 6, "62c6caf0669fa882efcea37bd6c7d5b23204260d51ee988ff0d2a414d01bfd9d7abf4680daa60a515bb6fd92f17f3adb"),
    ("record", 7, "b1c1a11545f8686444aa925e4dcc44f8266a861d0d00df050a1d06b8546e0bd13cce43d7435c56512aa7dc779faacbf5"),
    ("record", 8, "6ca1c20c21c517fa31d3668911b18c0573a52a7c2e2c0cfed3d0c9ea9c6faa84409b5722904d2ad9821d524b4ce3bd65"),
    ("record", 9, "e1d319abbcbb2ceff89fdbad38612ee854d97516b553f508d9bca09d467acfd990e5d6bad11b246b5e9bd620a80dd048"),
    ("record", 12, "25fbdf0466e84cd21ee98b13594104cd69beed6bf09eb60a0e506601748f08755b980a8d23940237d18d22374317092d"),
    ("record", 13, "b6fa113aa9e28260a257194a4423a30fd87b33481b94104e0c56caa1e9173bdb28dd8bc270dba2046c4ecb16d63ad879"),
    ("record", 14, "69a9978faad039b2e2df500be6d0be9fdeb9e155f6365eb4d3d98c0afb67608fdc291e9da061324ff41e6ed875c4e3c4"),
    ("record", 16, "e8247acf63008d9aa59614cc44a28087091e23453808bc75d4d0ba94e750a961b1efb38c8566b874d21a75b520e4f254"),
    ("record", 17, "ae94e568e53bfc38e103c95c60312b2f07cb2dfab071989bd2b5c09d2222f1d75d1b86379b4948e70d4e76ca711367c5"),
    ("record", 19, "33434eeee0b417be7a4ff6bb83802a17078d8d4e066a8fb49b1c8f613302f31f121be8e38a068853ac48659d80a63b25"),
    ("record", 20, "613c7594126ca03866f8ed8b4869b2aa611232cbd7d7492cf2109b826fa07e46de0b854807ccab257eb0cc7ba2507367"),
    ("record", 21, "a64a2708a077d131ce57af9625bb1afd29f2f33554bbf18b2d57cde114a41e8ec70c2cd8a63be0edff36d5d86a4eeb6c"),
    ("record", 22, "39857d0b3747e6535ea2697b4f7773230f4dd949ce6a6b39e91c2c49ad326c95af7264b89384f82b137d405eb6b2f245"),
    ("record", 23, "87423fbc3252c3039ca8744d72715d53e55ef085a3030681b1d084c18db08e449b0ba9fbd0047b518b9dda98b8daff8f"),
    ("record", 24, "fa5822f69bc05d2ac629880edd74d78f49b0d8f56d504658abeee2d9becee56af898558bd21b4b5e92733d0529703d65"),
    ("record", 25, "729cd370da9495aa9c0b44106810bbcc79591870babb0c4f2da3674a4294a1f0d55c656fe801317f6639c56e1fe888c0"),
    ("record", 26, "ad2b2c2f610727ffd0ca65de611ab31a6bc15c2f14c90940639c66d0b7b887748b7996f9ede5c8750a4485330ede8ce7"),
    ("record", 28, "50f70a666d7c617804709e4ae7aeed63a1c93de7f159accd0f7e969e6bdcb54cc83a3a478c22d9b13cd48d2d5f6313b0"),
    ("record", 29, "f2dd5c54b6282e6478264a0b4e07b90debf409c6109c571fd81cb60547e0139ea8d5c0fe9d612703094e157d194812ca"),
    ("record", 30, "b81d433d0f77370f866054a412f241fdac1fa594d009787f78710997dd893401b9593b6d56df40fca344dd4fd61c72ea"),
    ("record", 31, "b45a2ba1ceaa9c565a8c6c3bd16d3aaa21dd5fc3d88fa4cebce2d7b0578cc20ff53d4d63abb63ea9c2cd1db0dcf4753f"),
    ("record", 32, "c2235f9efc96dac479e0072420f6a19ef1e7d9577a71a60b02bcfe4ae3596cb1d287d40e67eb2fa4859cd8469b49a297"),
    ("record", 33, "147687ac087cdd864d200a60a8453bc294c267890b22f040f8844d4ab6cb52fd2ae8a8f512dc0bf57b4ba6ecc957f148"),
    ("record", 34, "026d81536510371e140c6f9b8cd3214ae97a6d62abff0eb4f0e78ef70d3c6f336e3a488e51bf66b27dfdea0cece41fda"),
    ("record", 35, "59fdbd5c3cc4ee374a9cbe7cce4580d2e9da14f0d3676fd4918574e2043c263047be801a1b6ba4dbc0ee0ee17753f409"),
    ("record", 36, "e8dbdd5fc4fa846c267079d6cbfd4d05c1fb87624155e54f220e587f01dc9df37bdb617bbf1e83211f2c22ac61a12b96"),
    ("record", 37, "61f15aff82c8075ff6a2ba8c9972a855bc31f4ff5cf09a6a48103c20dea3383a6c7ec60a5a73e9126dc87910b5c48d8e"),
    ("record", 38, "4918bb8829c97f265e8657460566ffa854fe664a0ee62d092365d05c487d8abf4bdda95d885a44f18302dd1c2dd987a8"),
    ("record", 39, "d648c7d48d0ba5a6afb9f114a111d046ea00b47416362ca5f405c44db5e7a7c82be9c550333c3a7b66f29caa6f96111d"),
    ("record", 40, "5e59c97c7038f941858bd6e6882d8546316edde6b20a61cb2d147745e638cd531b9c7f211b9a4de8df482d530d1ea070"),
    ("record", 41, "a6d8de02f230ed17e4d299040d1840f4cb0b477ba581c51db91a38f829a028207d60d0cbe75c04f810ee90803f27f2ce"),
    ("record", 42, "1716c441c725f23a371fadb17cbfa81b35c038685f439fa64b95c5259fee4f0a6be971e8f43a95eb55be14e6c1c36c11"),
    ("record", 43, "9e171b39a2eacdc90d66c944552043da64f268d76480eea786d0fc7926da2de26499cada96ace5a29ee7cbd72d4443f7"),
    ("record", 44, "6b7168bcea35054e08d2b1b254cbd0077f10eb78e5948b654d9addc572d58a98c1f399272c2cb6450f8de414d7153c66"),
    ("record", 45, "1dfead19c387685682935dd3d97557923f67529540ad6b1ccb917e0cdd63dec37da3d68e84f2a6ef41189549925b53ed"),
    ("record", 46, "cc0aaf39e4e9bf8154ff9cfb69d4c26775524bd6ec14cfcf1540283bef599058e9550a551a806b46c93fd3876732f38e"),
    ("record", 47, "03274fe0860e6c84c6ac2212a6789b564860492d85f322d9509f14bf6c125fe58759f7005d830545092094a92b8f66ea"),
    ("record", 48, "c0425f983d25b191a9bc5b51bb548cb4643ca93bf1fa13e5da5b039c6e1e08b7b4e85400d2d74c5480d55ff213e2b548"),
    ("record", 49, "251ba221bfe67225c081cd61f6d95a20d32a246c5183145bec2adbdb38871ca3bcf2df81a177f907bde97093edf46d9f"),
    ("record", 50, "2155c659aa7ad1c69363322c18f49b2a7c17ecec7c6e185673b8b518a6037271bde8751fffd2309b6aa8bf3c7f933ab4"),
    ("record", 54, "cf14173a8aa56c96b75161e26877bb7b6d769c2c97f0c968b4ce54c70834ea6dc7b7fca21f4f5c7802769c050008586f"),
    ("record", 55, "08843dc3e584e45718d79bf11514d2a458cba91204802d054d5f61edbfb913325cb70d59c4495bde9a48826d1f8602f0"),
    ("record", 56, "c11a3c5a12236e634f087f08ae6f60753f46b8b2237612ed44fbfaa05debbe357a3417d53dbed1fa295bbd93dbab08fc"),
    ("record", 57, "ea6b08b18c0c530b3012cdf5bc3de65eaa575b32e6e3f9df35cd574bc4dc90a7d7809ae48b1637cb1369fd219dc206f5"),
    ("record", 58, "2a727911343b4010bc99764d47802db09664b5aa363fbe1da04960069ede5c7b27871afa784aad270e640fc42e045f62"),
    ("record", 59, "2ed1865582df58e7fe8396c4eb059f52825d9c5f0c15dfa93e86bb192a0f51e43d522becc50185dacd307a787ae4a512"),
    ("record", 60, "adc5993f4a968a620144851528c1127a965674f27d82c4816415ee47c3014ca0e9d9973b97bdac4017516ff7baa84a3c"),
    ("keys", 1, "931d7979689a4adf7e85f417ddd036d57722b98a1ef91b075ffa7f4db0481c63e1a7d027d872f2570177301f47436ba2"),
    ("keys", 2, "77839fb20823c90091d8ed7bc911d40f6043ca224cf14a7792a2fd2dbc159e35d22ce0f4430e09b2a482067c46007258"),
    ("keys", 3, "cc3ab232e957e2c9fa6bdfbf5d6e0098e779f7c13616ba1386291b962ec1040ba7e2c9a58e6c3eda9d05ff586d83ff42"),
    ("keys", 4, "8a463499da60cefb1cb1f624a23ccd2cbc875667d5c6a92fbf14393494b9fd7172c19bedfaa94cfb6519bbd3f0fbe569"),
    ("secrets", 1, "09a4fc26158bf0fd734720b600a575efc2e538aab1ff9f095e4244415e0b90ce4e2fc9d20c4a4f1b1833a312ce587416"),
    ("secrets", 2, "da63a65481ab4eadf6ea668afc23ffa1b25aa83ad87bbe4eff7f75dfb57d97104905490a6f51e270888e83f352e7b3cb"),
    ("secrets", 3, "a71ea105d655550db33dca97ee05a18e45f6cda2844b6da54b2ac41faf4b540ac68f1bd6c39efa235fbaf37b8478e55c"),
    ("secrets", 4, "0158217ecf2b61ea788fcc8702cca1ec9ab59fb2ee0aa85f40a915fa69a5aecc3fdaf5f4acc60114e1d5bd10e335f1d3"),
    ("secrets", 5, "c334e313985cf49c42f8eaa98a1a94fb4aa457e732a83a5933bd0a158133562373d3ab7b0859a36d944345a3ed10ac1e"),
    ("secrets", 6, "8170fb8364c4c885b66fd79c04e75fcb3737798cdee5280321ecae6042a2f231dd041b042218c79b879871803d4aea6f"),
];

#[test]
fn compatibility_released_steps_are_held_as_they_were_released() -> Result<(), Failure> {
    let now = recorded_now();
    let wanted: Vec<(&str, i64, String)> = RELEASED.iter().map(|(database, number, checksum)| (*database, *number, (*checksum).to_owned())).collect();
    if now != wanted {
        return Err(Failure::unequal("the steps now, each as it was released", &wanted, &now));
    }
    for (database, number, _checksum) in RELEASED {
        if database != "record" {
            continue;
        }
        match Step::at(number) {
            Ok(Number::Step(step)) if step.compat() == Compat::Compatible => {}
            Ok(Number::Step(step)) if step == Step::RowSecurity && step.compat() == Compat::Breaking => {}
            Ok(Number::Step(step)) => return Err(Failure::unequal("the verdict of a released step", &Compat::Compatible, &step.compat()).within(&(database, number))),
            Ok(Number::Retired(retired)) => return Err(Failure::unequal("what a released number names", "a step", &retired).within(&(database, number))),
            Err(past) => return Err(Failure::unequal("what a released number names", "a step", &past).within(&(database, number))),
        }
    }
    for (database, migrations) in [("keys", KeyStore::migrations()), ("secrets", seeds::migrations())] {
        for (held, number, _checksum) in &RELEASED {
            if *held != database {
                continue;
            }
            let Some(migration) = migrations.iter().find(|migration| migration.version == *number) else {
                return Err(Failure::missing("released step in its migrator", &(database, number)));
            };
            if migration.description.is_empty() {
                return Err(Failure::missing("description of a released step", &(database, number)));
            }
        }
    }
    Ok(())
}

/// The numbers the later build simulates must be free: a retired number is never given again (defects.md row 79).
#[test]
fn the_later_builds_simulated_numbers_are_not_retired() -> Result<(), Failure> {
    for number in [past_last(1)?, past_last(2)?] {
        match Step::at(number) {
            Err(Past::Last) => {}
            Ok(named @ (Number::Retired(_) | Number::Step(_))) => return Err(Failure::unequal("what the later build's simulated number names", "a number free to take", &named).within(&number)),
        }
    }
    Ok(())
}
