//! Every refusal the engine gives: one variant and one code per cause (JG600 to JG699). The refusals of the units below
//! pass up whole, each showing its own code. Every error of the database library becomes one of these variants, never a
//! string; a database's own code is its five characters, made only by `Refusal::state`, never a bare string. A refusal is a value, never a panic
//! (founder-rulings.md#the-test, founder-rulings.md#no-sql-and-strict-code).

use action::refusal::Refusal as ActionRefusal;
use crate::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use seal::refusal::Refusal as SealRefusal;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::refusal::Refusal as TriggerRefusal;
use crate::cause::Cause;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::recorded::fault::Fault;
use crate::timed::refusal::Refusal as TimedRefusal;
use crate::words::{Said, Words};
use sqlx::error::DatabaseError;
use sqlx::migrate::MigrateError;
use base::refusal::Refusal as UnitRefusal;
use ::store::tag::TagRefusal;

/// A database's SQLSTATE: its class, two characters, and its subclass, three, each a digit or a capital letter
/// (PostgreSQL, Appendix A). Its fields are private and `parse` is its one maker, so no state outside that charset exists.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SqlState {
    class: [u8; 2],
    subclass: [u8; 3],
}

impl SqlState {
    /// Outside text naming a SQLSTATE.
    ///
    /// # Errors
    /// `SqlStateMalformed` unless it is five characters, each a digit or a capital letter.
    pub fn parse(text: &str) -> Result<Self, Refusal> {
        if !text.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_uppercase()) {
            return Err(Refusal::SqlStateMalformed);
        }
        let [c0, c1, s0, s1, s2] = <[u8; 5]>::try_from(text.as_bytes()).map_err(|_not_five| Refusal::SqlStateMalformed)?;
        Ok(Self { class: [c0, c1], subclass: [s0, s1, s2] })
    }

    /// The five characters, class first, as the database shows them.
    #[must_use]
    pub const fn characters(&self) -> [u8; 5] {
        let [c0, c1] = self.class;
        let [s0, s1, s2] = self.subclass;
        [c0, c1, s0, s1, s2]
    }
}

impl PartialEq<[u8; 5]> for SqlState {
    fn eq(&self, other: &[u8; 5]) -> bool {
        self.characters() == *other
    }
}

/// Why a wall's founding act was not applied: the cause its refusal, or its repeat of one, records, or its trigger's refusal.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unfounded {
    /// The act was refused with this cause.
    Refused(Cause),
    /// The act's trigger was not proven.
    Unproven(TriggerRefusal),
}

/// The two versions of a step the migrator refused for its place among the steps applied: the step's own, and the latest
/// applied. Made only from the migrator's refusal (`Refusal::of_migrate`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unordered {
    step: i64,
    latest: i64,
}

impl Unordered {
    /// The version of the step refused.
    #[must_use]
    pub const fn step(&self) -> i64 {
        self.step
    }

    /// The version of the latest step applied.
    #[must_use]
    pub const fn latest(&self) -> i64 {
        self.latest
    }
}

/// Why the engine refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused.
    Unit(UnitRefusal),
    /// The trigger unit refused.
    Trigger(TriggerRefusal),
    /// The transaction unit refused.
    Transaction(TransactionRefusal),
    /// The record unit refused.
    Record(RecordRefusal),
    /// The seal refused: a block, a table name, a count or a comparison.
    Seal(SealRefusal),
    /// The declarations refused (rule 13).
    Declaration(FactRefusal),
    /// The node unit refused.
    Node(NodeRefusal),
    /// The action unit refused.
    Action(ActionRefusal),
    /// The record of commands refused (design.md section 9).
    Recorded(Fault),
    /// A trigger kind, its declaration or one of its causes refused (JG790 to JG799).
    Timed(TimedRefusal),
    /// The wall's declaration rows break a rule of kinds: a row a declaration could not have made.
    Kind(KindRule),
    /// The version an act carries was refused at a door of `Carried` when the writer read it again to name the units that block its
    /// move: the door's own refusal, whole, showing its own code.
    Carry(Cause),
    /// A developer's body is no body: not JSON, or not the body's shape (JG1700, JG1701).
    Body(crate::body::refusal::Refusal),
    /// The database library refused its own setup: a bad url or a configuration it cannot read.
    ConfigurationInvalid,
    /// The database library was given an argument it refuses.
    ArgumentInvalid,
    /// A unique or primary key was violated (SQLSTATE 23505).
    UniqueViolation(SqlState),
    /// A foreign key was violated (SQLSTATE 23503).
    ForeignKeyViolation(SqlState),
    /// A not-null column was given null (SQLSTATE 23502).
    NotNullViolation(SqlState),
    /// A check was violated (SQLSTATE 23514).
    CheckViolation(SqlState),
    /// The database returned an error of another SQLSTATE, with that state.
    DatabaseOther(SqlState),
    /// The database returned an error with no SQLSTATE.
    DatabaseNoState,
    /// The database's SQLSTATE is not five characters of digits and capital letters.
    SqlStateMalformed,
    /// The connection failed.
    Io,
    /// The secure connection failed.
    Tls,
    /// The database spoke outside the protocol.
    Protocol,
    /// A query that needed a row returned none, or the database answered an insert with another count of rows than the insert states.
    RowNotFound,
    /// A type the query names does not exist.
    TypeNotFound,
    /// A column index is past the row's columns.
    ColumnIndexOutOfBounds,
    /// The row has no column of that name.
    ColumnNotFound,
    /// A column's value could not be decoded as the type asked.
    ColumnDecode,
    /// A value could not be encoded.
    Encode,
    /// A value could not be decoded.
    Decode,
    /// The any-driver mapping failed.
    AnyDriver,
    /// No connection became free in time.
    PoolTimedOut,
    /// The pool is closed.
    PoolClosed,
    /// A background worker of the library crashed.
    WorkerCrashed,
    /// The migrator found the applied step of this version, whose statement changed.
    MigrationMismatch(i64),
    /// The migrator could not read its steps.
    MigrationSource,
    /// The step of this version was applied before and the migrator no longer holds it.
    MigrationMissing(i64),
    /// The step of this version is not in the migrator's source.
    MigrationNotPresent(i64),
    /// A step is older than the latest step applied: both versions.
    MigrationTooOld(Unordered),
    /// A step is newer than the latest step applied, with a step between them not applied: both versions.
    MigrationTooNew(Unordered),
    /// The step of this version is in the database, marked breaking, and the migrator does not hold it: this build is too old to
    /// run on that database (`migrate::Compat`).
    MigrationBreaking(i64),
    /// The step of this version is recorded with no verdict, or with one that is neither compatible nor breaking: the run of
    /// the steps refuses it rather than defaulting (`migrate::Compat::read`).
    MigrationVerdict(i64),
    /// The step of this version was applied in part and left dirty.
    MigrationDirty(i64),
    /// The migrator was asked to force-drop a database, which only Postgres does.
    MigrationForceNotSupported,
    /// The migrator returned an error of a kind the library added after this version of the engine.
    MigrationUnlisted,
    /// The library could not begin a transaction (`sqlx::Error::BeginFailed`). JG623, the code this cause had under the name
    /// `TransactionStateInvalid`, is retired and never reused.
    BeginFailed,
    /// The library was given a savepoint statement it refuses.
    SavePointInvalid,
    /// A kind of error the library added that this version of the engine does not name.
    SqlxUnlisted,
    /// A statement carries a value of a kind the contract does not use.
    ValueNotBound,
    /// A statement carries a number that the database's integer cannot hold.
    ValueOutOfRange,
    /// The wall's writer is closed and takes no command.
    WriterClosed,
    /// The writer took the command but its answer was lost.
    AnswerLost,
    /// A replayed clock has no time left for a command.
    ReplayExhausted,
    /// The founding act was refused or its trigger unproven, with why: the wall's first key is not kept with it.
    FoundingNotApplied(Unfounded),
    /// Rows the record's reader read could not be read by their units: each row's refusal, whole, in the order the rows were read,
    /// never only the first.
    RowsUnreadable(Vec<Refusal>),
    /// The wall's writer stopped on its own, with the refusal that stopped it, whole: a caller after the stop is told why, never only
    /// that the writer is closed (`WriterClosed` is a writer its owner closed).
    WriterStopped(Box<Refusal>),
    /// The wall has a writer already: one writer per wall.
    WallAlreadyOpen,
    /// The wall has no writer.
    WallNotOpen,
    /// A statement carries more parameters than the protocol's 16-bit count can state (65,535): it is never sent.
    StatementTooWide,
    /// The wall's writer task did not end by itself: it was cancelled or it failed.
    WriterCrashed,
    /// The batch a writer unwinds after a failure is one that committed: the committed batches at the front were answered first,
    /// so the one unwound is never one of them.
    UnwoundBatchCommitted,
    /// The batch a writer unwinds after a failure was rolled back for a failure before it, with no failed batch before it.
    UnwoundBatchDropped,
    /// The batch a writer unwinds after a failure had not ended: every batch in flight ends before one is unwound.
    UnwoundBatchFlying,
    /// A reader asked for the rows grouped under a key no group was seeded with: every key a reader asks for is seeded where its
    /// groups are built, so a key with no rows is an empty group, and a key never seeded is refused, never read as no rows.
    GroupKeyUnexpected,
    /// A reading of the database's time that covers an ask holds no time: the reading task publishes none such.
    TimeUnread,
    /// The database pool the wall's writers take their connections from allows none, so no writer can write: the wall is not opened.
    PoolAllowsNoConnection,
    /// A stored act has a trigger and no action: the record holds what no writer writes.
    ActWithoutAction,
    /// A replayed outcome is of a trigger that was not proven: it holds no time to replay.
    ReplayOfUnproven,
    /// A stored version's fields give a version, but not the number the row states (the seal's verifier).
    StoredVersionNumberDiffers,
    /// A stored transaction names a trigger the store no longer holds, so its paths cannot be checked against it (the
    /// seal's verifier), or a trigger the writer's memory cannot read the agent of.
    StoredTriggerGone,
    /// A stored start, or a node's first version, names a transaction the store holds no header of, or a node has fact rows and no
    /// version: the unit or the node has no owner the writer's memory can read.
    StoredRowUnowned,
    /// The writer's count of answers nobody waited for passed the largest count it holds: the run's account is refused, never
    /// held at its largest value.
    UnheardBeyondCount,
    /// The key service holds no key for the wall, or cannot be reached: the wall cannot be written and its rows cannot be
    /// read for use (design.md E4).
    WallKeyUnavailable,
    /// A row's tag is not the tag of its row under the wall's key: the engine does not use the row, and the wall stops
    /// writes (design.md E4 and section 11).
    RowTagFailed,
    /// The wall stopped writes after a row failed its tag; reads continue. Section 11 now holds out only the units the failing
    /// rows touch (`cause::Held::UnitHeldOut`), so no writer answers with it; the case stays until the tests that name it follow the ruling.
    WallStopped,
    /// The wall key could not start a tag.
    RowTagKeyUnusable,
    /// The act was refused `MoveBreaksUnit`, which only an act that carries a version gets, and the writer's second read of the act finds
    /// no version in its action.
    CarriedVersionAbsent,
    /// No block of the wall was committed at or before the business date asked: the date has no head, and the read refuses
    /// it rather than answer from the tip (founder-rulings.md, 2026-11-29, "D1").
    NoHeadAtDate,
    /// The fact a kind marks as its business date holds a value that is no time: the marker names no date to read by.
    BusinessDateNotTime,
    /// The kind marks no business date, so there is no attribute to read its facts by.
    NoBusinessDateMarked,
    /// The attempts timer's minute was struck by hand at a writer whose timer is the minute itself: only a writer on
    /// `Clock::Hand` takes it (Decided 2026-11-15c, founder-rulings.md#identity-agent-permission: "on a timer of one minute").
    TimerNotByHand,
    /// The count of a wall's unproven attempts of one refusal passed the largest count a row holds: the count is refused,
    /// never held at its largest value.
    AttemptsBeyondCount,
    /// The transaction asked about wrote no action in the wall: a refused act, or a transaction the wall does not hold.
    TransactionWroteNoAction,
    /// A failure, then a second failure met while undoing what the first left (a transaction's rollback, a writer's close): both
    /// kept, the cause first.
    Undoing(Box<(Refusal, Refusal)>),
    /// A chain a writer would resume from is not intact: its blocks do not hold together or do not match the published head. The
    /// seal's report of what it found is carried whole.
    ChainNotIntact(Box<seal::verify::Report<std::convert::Infallible>>),
    /// The key service could not make a personal value's AEAD key: its wrapping key is unusable (design.md section 10).
    ValueKeyUnusable,
    /// A personal value could not be sealed or opened: the plaintext or the sealed bytes were refused by the AEAD, or the bytes
    /// are no sealed value (design.md section 10).
    ValueSealFailed,
    /// The key service holds no key for the personal value asked for: it was never drawn, or it was destroyed by erasure
    /// (design.md section 10, brief.md promise 11).
    ValueErased,
    /// The caller holds no grant for erasure: the act would destroy a personal value's key without authority (design.md 4.5).
    EraseNotGranted,
    /// The erasure names a fact no kind in force marks sensitive: only a sensitive value is sealed under a key of its own, so the
    /// writer refuses the erasure whole and destroys no key (ADR 0012, Enforcement).
    EraseNotSensitive,
    /// The key service holds another data key for the value: two writers sealed it, which one writer per wall forbids
    /// (design.md section 8).
    ValueKeyConflict,
}

impl Refusal {
    /// `cause`, then `undone`, the failure met while undoing what it left: both kept (`Undoing`).
    #[must_use]
    pub fn undoing(cause: Self, undone: Self) -> Self {
        Self::Undoing(Box::new((cause, undone)))
    }

    /// Outside text naming a SQLSTATE, as the five characters a refusal carries.
    ///
    /// # Errors
    /// `SqlStateMalformed` unless it is five characters of digits and capital letters.
    pub fn state(text: &str) -> Result<SqlState, Self> {
        SqlState::parse(text)
    }

    /// The database's SQLSTATE, for the refusals that carry one.
    #[must_use]
    pub fn sql_state(&self) -> Option<SqlState> {
        match self {
            Self::UniqueViolation(state)
            | Self::ForeignKeyViolation(state)
            | Self::NotNullViolation(state)
            | Self::CheckViolation(state)
            | Self::DatabaseOther(state) => Some(state.clone()),
            Self::Unit(_)
            | Self::Trigger(_)
            | Self::Transaction(_)
            | Self::Record(_)
            | Self::Seal(_)
            | Self::Declaration(_)
            | Self::Node(_)
            | Self::Action(_)
            | Self::Recorded(_)
            | Self::Timed(_)
            | Self::Kind(_)
            | Self::Carry(_)
            | Self::Body(_)
            | Self::Undoing(_)
            | Self::ChainNotIntact(_)
            | Self::TransactionWroteNoAction
            | Self::ConfigurationInvalid
            | Self::ArgumentInvalid
            | Self::DatabaseNoState
            | Self::SqlStateMalformed
            | Self::Io
            | Self::Tls
            | Self::Protocol
            | Self::RowNotFound
            | Self::TypeNotFound
            | Self::ColumnIndexOutOfBounds
            | Self::ColumnNotFound
            | Self::ColumnDecode
            | Self::Encode
            | Self::Decode
            | Self::AnyDriver
            | Self::PoolTimedOut
            | Self::PoolClosed
            | Self::WorkerCrashed
            | Self::MigrationMismatch(_)
            | Self::MigrationSource
            | Self::MigrationMissing(_)
            | Self::MigrationNotPresent(_)
            | Self::MigrationTooOld(_)
            | Self::MigrationTooNew(_)
            | Self::MigrationBreaking(_)
            | Self::MigrationVerdict(_)
            | Self::MigrationDirty(_)
            | Self::MigrationForceNotSupported
            | Self::MigrationUnlisted
            | Self::BeginFailed
            | Self::SavePointInvalid
            | Self::SqlxUnlisted
            | Self::ValueNotBound
            | Self::ValueOutOfRange
            | Self::WriterClosed
            | Self::AnswerLost
            | Self::ReplayExhausted
            | Self::FoundingNotApplied(_)
            | Self::RowsUnreadable(_)
            | Self::WriterStopped(_)
            | Self::WallAlreadyOpen
            | Self::WallNotOpen
            | Self::StatementTooWide
            | Self::WriterCrashed
            | Self::UnwoundBatchCommitted
            | Self::UnwoundBatchDropped
            | Self::UnwoundBatchFlying
            | Self::GroupKeyUnexpected
            | Self::TimeUnread
            | Self::PoolAllowsNoConnection
            | Self::ActWithoutAction
            | Self::ReplayOfUnproven
            | Self::StoredVersionNumberDiffers
            | Self::StoredTriggerGone
            | Self::StoredRowUnowned
            | Self::UnheardBeyondCount
            | Self::WallKeyUnavailable
            | Self::RowTagFailed
            | Self::WallStopped
            | Self::RowTagKeyUnusable
            | Self::TimerNotByHand
            | Self::CarriedVersionAbsent
            | Self::NoHeadAtDate
            | Self::BusinessDateNotTime
            | Self::NoBusinessDateMarked
            | Self::AttemptsBeyondCount
            | Self::ValueKeyUnusable
            | Self::ValueSealFailed
            | Self::ValueErased
            | Self::EraseNotGranted
            | Self::EraseNotSensitive
            | Self::ValueKeyConflict => None,
        }
    }

    /// The refusal for an error the database itself returned, by its SQLSTATE.
    fn of_database(database: &dyn DatabaseError) -> Self {
        let Some(text) = database.code() else {
            return Self::DatabaseNoState;
        };
        match Self::state(&text) {
            Ok(state) => Self::of_state(state),
            Err(refusal) => refusal,
        }
    }

    /// The refusal a SQLSTATE names. The state is the one source: the library's `ErrorKind` is a projection of it
    /// (sqlx-postgres 0.8.6, `PgDatabaseError::kind`, maps these four states and calls every other `Other`), so it is not
    /// read, and no kind the library may add later can stand between the state and its refusal. A state of none of the four
    /// is `DatabaseOther`, which keeps its five characters.
    fn of_state(state: SqlState) -> Self {
        match &state.characters() {
            b"23505" => Self::UniqueViolation(state),
            b"23503" => Self::ForeignKeyViolation(state),
            b"23502" => Self::NotNullViolation(state),
            b"23514" => Self::CheckViolation(state),
            _another => Self::DatabaseOther(state),
        }
    }

    /// The refusal for an error of the migrator: one variant for each cause it names. A step the database refused is the
    /// database's own refusal, whole.
    #[must_use]
    pub fn of_migrate(error: &MigrateError) -> Self {
        // The library's enum may grow and keeps one deprecated case, which a build with every warning an error cannot name,
        // so each cause is asked for in turn and what is left is `MigrationUnlisted`, a case of its own.
        if let MigrateError::Execute(refused) | MigrateError::ExecuteMigration(refused, _) = error {
            return Self::of_sqlx(refused);
        }
        if matches!(error, MigrateError::Source(_)) {
            return Self::MigrationSource;
        }
        if let MigrateError::VersionMissing(version) = error {
            return Self::MigrationMissing(*version);
        }
        if let MigrateError::VersionMismatch(version) = error {
            return Self::MigrationMismatch(*version);
        }
        if let MigrateError::VersionNotPresent(version) = error {
            return Self::MigrationNotPresent(*version);
        }
        if let MigrateError::VersionTooOld(step, latest) = error {
            return Self::MigrationTooOld(Unordered { step: *step, latest: *latest });
        }
        if let MigrateError::VersionTooNew(step, latest) = error {
            return Self::MigrationTooNew(Unordered { step: *step, latest: *latest });
        }
        if matches!(error, MigrateError::ForceNotSupported) {
            return Self::MigrationForceNotSupported;
        }
        if let MigrateError::Dirty(version) = error {
            return Self::MigrationDirty(*version);
        }
        Self::MigrationUnlisted
    }

    /// The refusal for an error of the database library: one variant for each cause it names. sqlx 0.8.6 marks
    /// `sqlx::Error` `#[non_exhaustive]`, so the last arm (`SqlxUnlisted`) is the compiler's demand, not a choice: a match
    /// that names every case of the library and no other arm does not compile.
    ///
    /// ```compile_fail,E0004
    /// fn every(error: &sqlx::Error) {
    ///     match error {
    ///         sqlx::Error::Database(_) | sqlx::Error::Configuration(_) | sqlx::Error::InvalidArgument(_) | sqlx::Error::Io(_)
    ///         | sqlx::Error::Tls(_) | sqlx::Error::Protocol(_) | sqlx::Error::RowNotFound | sqlx::Error::TypeNotFound { .. }
    ///         | sqlx::Error::ColumnIndexOutOfBounds { .. } | sqlx::Error::ColumnNotFound(_) | sqlx::Error::ColumnDecode { .. }
    ///         | sqlx::Error::Encode(_) | sqlx::Error::Decode(_) | sqlx::Error::AnyDriverError(_) | sqlx::Error::PoolTimedOut
    ///         | sqlx::Error::PoolClosed | sqlx::Error::WorkerCrashed | sqlx::Error::Migrate(_)
    ///         | sqlx::Error::InvalidSavePointStatement | sqlx::Error::BeginFailed => {}
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn of_sqlx(error: &sqlx::Error) -> Self {
        match error {
            sqlx::Error::Database(database) => Self::of_database(&**database),
            sqlx::Error::Configuration(_) => Self::ConfigurationInvalid,
            sqlx::Error::InvalidArgument(_) => Self::ArgumentInvalid,
            sqlx::Error::Io(_) => Self::Io,
            sqlx::Error::Tls(_) => Self::Tls,
            sqlx::Error::Protocol(_) => Self::Protocol,
            sqlx::Error::RowNotFound => Self::RowNotFound,
            sqlx::Error::TypeNotFound { .. } => Self::TypeNotFound,
            sqlx::Error::ColumnIndexOutOfBounds { .. } => Self::ColumnIndexOutOfBounds,
            sqlx::Error::ColumnNotFound(_) => Self::ColumnNotFound,
            sqlx::Error::ColumnDecode { .. } => Self::ColumnDecode,
            sqlx::Error::Encode(_) => Self::Encode,
            sqlx::Error::Decode(_) => Self::Decode,
            sqlx::Error::AnyDriverError(_) => Self::AnyDriver,
            sqlx::Error::PoolTimedOut => Self::PoolTimedOut,
            sqlx::Error::PoolClosed => Self::PoolClosed,
            sqlx::Error::WorkerCrashed => Self::WorkerCrashed,
            sqlx::Error::Migrate(migrate) => Self::of_migrate(migrate),
            sqlx::Error::InvalidSavePointStatement => Self::SavePointInvalid,
            sqlx::Error::BeginFailed => Self::BeginFailed,
            unlisted => Self::of_unlisted(unlisted),
        }
    }

    /// The library marks its error enum as one that may grow: a kind added later is named here, not guessed.
    const fn of_unlisted(_added: &sqlx::Error) -> Self {
        Self::SqlxUnlisted
    }
}

base::coded! {
    Refusal passes [Unit = 1, Trigger = 2, Transaction = 3, Record = 4, Seal = 5, Declaration = 6, Node = 7, Action = 8, Recorded = 9, Timed = 10, Kind = 11, Carry = 12, Body = 13]
    carries [
        UniqueViolation = base::Code::UniqueViolation,
        ForeignKeyViolation = base::Code::ForeignKeyViolation,
        NotNullViolation = base::Code::NotNullViolation,
        CheckViolation = base::Code::CheckViolation,
        DatabaseOther = base::Code::DatabaseOther,
        Undoing = base::Code::Undoing,
        ChainNotIntact = base::Code::ChainNotIntact,
        FoundingNotApplied = base::Code::FoundingNotApplied,
        RowsUnreadable = base::Code::RowsUnreadable,
        WriterStopped = base::Code::WriterStopped,
        MigrationMismatch = base::Code::MigrationMismatch,
        MigrationMissing = base::Code::MigrationMissing,
        MigrationNotPresent = base::Code::MigrationNotPresent,
        MigrationTooOld = base::Code::MigrationTooOld,
        MigrationTooNew = base::Code::MigrationTooNew,
        MigrationDirty = base::Code::MigrationDirty,
        MigrationBreaking = base::Code::MigrationBreaking,
        MigrationVerdict = base::Code::MigrationVerdict,
    ]
    ConfigurationInvalid = base::Code::ConfigurationInvalid,
    DatabaseNoState = base::Code::DatabaseNoState,
    SqlStateMalformed = base::Code::SqlStateMalformed,
    Io = base::Code::Io,
    Tls = base::Code::Tls,
    Protocol = base::Code::Protocol,
    RowNotFound = base::Code::RowNotFound,
    TypeNotFound = base::Code::TypeNotFound,
    ColumnIndexOutOfBounds = base::Code::ColumnIndexOutOfBounds,
    ColumnNotFound = base::Code::ColumnNotFound,
    ColumnDecode = base::Code::ColumnDecode,
    Encode = base::Code::Encode,
    Decode = base::Code::Decode,
    AnyDriver = base::Code::AnyDriver,
    PoolTimedOut = base::Code::PoolTimedOut,
    PoolClosed = base::Code::PoolClosed,
    WorkerCrashed = base::Code::WorkerCrashed,
    SqlxUnlisted = base::Code::SqlxUnlisted,
    ValueNotBound = base::Code::ValueNotBound,
    ValueOutOfRange = base::Code::ValueOutOfRange,
    WriterClosed = base::Code::WriterClosed,
    AnswerLost = base::Code::AnswerLost,
    ReplayExhausted = base::Code::ReplayExhausted,
    WallAlreadyOpen = base::Code::WallAlreadyOpen,
    WallNotOpen = base::Code::WallNotOpen,
    StatementTooWide = base::Code::StatementTooWide,
    ArgumentInvalid = base::Code::ArgumentInvalid,
    MigrationSource = base::Code::MigrationSource,
    MigrationForceNotSupported = base::Code::MigrationForceNotSupported,
    MigrationUnlisted = base::Code::MigrationUnlisted,
    SavePointInvalid = base::Code::SavePointInvalid,
    WriterCrashed = base::Code::WriterCrashed,
    UnwoundBatchCommitted = base::Code::UnwoundBatchCommitted,
    UnwoundBatchDropped = base::Code::UnwoundBatchDropped,
    UnwoundBatchFlying = base::Code::UnwoundBatchFlying,
    GroupKeyUnexpected = base::Code::GroupKeyUnexpected,
    TimeUnread = base::Code::TimeUnread,
    ActWithoutAction = base::Code::ActWithoutAction,
    ReplayOfUnproven = base::Code::ReplayOfUnproven,
    StoredVersionNumberDiffers = base::Code::StoredVersionNumberDiffers,
    StoredTriggerGone = base::Code::StoredTriggerGone,
    StoredRowUnowned = base::Code::StoredRowUnowned,
    UnheardBeyondCount = base::Code::UnheardBeyondCount,
    WallKeyUnavailable = base::Code::WallKeyUnavailable,
    RowTagFailed = base::Code::RowTagFailed,
    WallStopped = base::Code::WallStopped,
    RowTagKeyUnusable = base::Code::RowTagKeyUnusable,
    TimerNotByHand = base::Code::TimerNotByHand,
    AttemptsBeyondCount = base::Code::AttemptsBeyondCount,
    CarriedVersionAbsent = base::Code::CarriedVersionAbsent,
    NoHeadAtDate = base::Code::NoHeadAtDate,
    BusinessDateNotTime = base::Code::BusinessDateNotTime,
    NoBusinessDateMarked = base::Code::NoBusinessDateMarked,
    PoolAllowsNoConnection = base::Code::PoolAllowsNoConnection,
    BeginFailed = base::Code::BeginFailed,
    TransactionWroteNoAction = base::Code::TransactionWroteNoAction,
    ValueSealFailed = base::Code::ValueSealFailed,
    ValueErased = base::Code::EngineValueErased,
    EraseNotGranted = base::Code::EraseNotGranted,
    EraseNotSensitive = base::Code::EraseNotSensitive,
    ValueKeyConflict = base::Code::ValueKeyConflict,
    ValueKeyUnusable = base::Code::ValueKeyUnusable,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code, where it has words; one it passes up from a unit below says that unit's.
    #[must_use]
    pub const fn words(&self) -> Option<Said> {
        match self {
            Self::NoHeadAtDate => Some(Said::Own(Words::new("No block of the organization was committed at or before the business date asked.", "Ask a date on or after the first committed block of the organization."))),
            Self::BusinessDateNotTime => Some(Said::Own(Words::new("The fact a kind marks as its business date holds a value that is not a time.", "Store a time in the business date fact, or mark a different attribute."))),
            Self::NoBusinessDateMarked => Some(Said::Own(Words::new("The kind marks no business date, so there is no attribute to read its facts by.", "Mark a business date attribute on the kind first."))),
            Self::TransactionWroteNoAction => Some(Said::Own(Words::new("The transaction asked about wrote no action in the organization; it was refused, or the organization does not hold it.", "Check the transaction id: only an applied act writes an action."))),
            Self::ValueErased => Some(Said::Own(Words::new("The sensitive value needed is sealed and its key was destroyed by erasure; the value cannot be opened.", "Change the act so it does not read the erased value."))),
            Self::EraseNotGranted => Some(Said::Own(Words::new("The caller holds no grant for erasure; the act would destroy a personal value's key without authority.", "Ask an agent holding the erasure grant to make the act."))),
            Self::EraseNotSensitive => Some(Said::Own(Words::new("The erasure names a fact that no kind in force marks sensitive; only a sensitive value has a key of its own to destroy.", "Name only the facts the unit's kind marks sensitive."))),
            Self::Unit(passed) => Some(passed.words()),
            Self::Trigger(passed) => Some(passed.words()),
            Self::Transaction(passed) => Some(passed.words()),
            Self::Record(passed) => Some(passed.words()),
            Self::Seal(passed) => Some(passed.words()),
            Self::Declaration(passed) => Some(passed.words()),
            Self::Node(passed) => Some(passed.words()),
            Self::Action(passed) => Some(passed.words()),
            Self::Recorded(passed) => Some(Said::Own(passed.words())),
            Self::Timed(passed) => Some(passed.words()),
            Self::Kind(passed) => Some(passed.words()),
            Self::Carry(passed) => Some(passed.words()),
            Self::Body(passed) => Some(Said::Own(passed.words())),
            Self::ConfigurationInvalid | Self::ArgumentInvalid | Self::UniqueViolation(_) | Self::ForeignKeyViolation(_) | Self::NotNullViolation(_) | Self::CheckViolation(_) | Self::DatabaseOther(_) | Self::DatabaseNoState | Self::SqlStateMalformed | Self::Io | Self::Tls | Self::Protocol | Self::RowNotFound | Self::TypeNotFound | Self::ColumnIndexOutOfBounds | Self::ColumnNotFound | Self::ColumnDecode | Self::Encode | Self::Decode | Self::AnyDriver | Self::PoolTimedOut | Self::PoolClosed | Self::WorkerCrashed | Self::MigrationMismatch(_) | Self::MigrationSource | Self::MigrationMissing(_) | Self::MigrationNotPresent(_) | Self::MigrationTooOld(_) | Self::MigrationTooNew(_) | Self::MigrationBreaking(_) | Self::MigrationVerdict(_) | Self::MigrationDirty(_) | Self::MigrationForceNotSupported | Self::MigrationUnlisted | Self::BeginFailed | Self::SavePointInvalid | Self::SqlxUnlisted | Self::ValueNotBound | Self::ValueOutOfRange | Self::WriterClosed | Self::AnswerLost | Self::ReplayExhausted | Self::FoundingNotApplied(_) | Self::RowsUnreadable(_) | Self::WriterStopped(_) | Self::WallAlreadyOpen | Self::WallNotOpen | Self::StatementTooWide | Self::WriterCrashed | Self::UnwoundBatchCommitted | Self::UnwoundBatchDropped | Self::UnwoundBatchFlying | Self::GroupKeyUnexpected | Self::TimeUnread | Self::PoolAllowsNoConnection | Self::ActWithoutAction | Self::ReplayOfUnproven | Self::StoredVersionNumberDiffers | Self::StoredTriggerGone | Self::StoredRowUnowned | Self::UnheardBeyondCount | Self::WallKeyUnavailable | Self::RowTagFailed | Self::WallStopped | Self::RowTagKeyUnusable | Self::CarriedVersionAbsent | Self::TimerNotByHand | Self::AttemptsBeyondCount | Self::Undoing(_) | Self::ChainNotIntact(_) | Self::ValueKeyUnusable | Self::ValueSealFailed | Self::ValueKeyConflict => None,
        }
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

impl From<TriggerRefusal> for Refusal {
    fn from(passed: TriggerRefusal) -> Self {
        Self::Trigger(passed)
    }
}

impl From<TransactionRefusal> for Refusal {
    fn from(passed: TransactionRefusal) -> Self {
        Self::Transaction(passed)
    }
}

impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        Self::Record(passed)
    }
}

impl From<SealRefusal> for Refusal {
    fn from(passed: SealRefusal) -> Self {
        Self::Seal(passed)
    }
}

impl From<FactRefusal> for Refusal {
    fn from(passed: FactRefusal) -> Self {
        Self::Declaration(passed)
    }
}

impl From<DeclarationRefusal> for Refusal {
    fn from(passed: DeclarationRefusal) -> Self {
        Self::Declaration(passed.into())
    }
}

impl From<NodeRefusal> for Refusal {
    fn from(passed: NodeRefusal) -> Self {
        Self::Node(passed)
    }
}

impl From<ActionRefusal> for Refusal {
    fn from(passed: ActionRefusal) -> Self {
        Self::Action(passed)
    }
}

impl From<TimedRefusal> for Refusal {
    fn from(passed: TimedRefusal) -> Self {
        Self::Timed(passed)
    }
}

impl From<KindRule> for Refusal {
    fn from(passed: KindRule) -> Self {
        Self::Kind(passed)
    }
}

impl From<crate::body::refusal::Refusal> for Refusal {
    fn from(passed: crate::body::refusal::Refusal) -> Self {
        Self::Body(passed)
    }
}

impl From<Fault> for Refusal {
    fn from(passed: Fault) -> Self {
        Self::Recorded(passed)
    }
}

impl From<TagRefusal> for Refusal {
    fn from(passed: TagRefusal) -> Self {
        match passed {
            TagRefusal::KeyUnusable => Self::RowTagKeyUnusable,
            TagRefusal::Mismatch => Self::RowTagFailed,
        }
    }
}

impl From<sqlx::Error> for Refusal {
    fn from(error: sqlx::Error) -> Self {
        Self::of_sqlx(&error)
    }
}
