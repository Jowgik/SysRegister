//! Policy limits: the one owner of every size, count and wait the platform chooses. Each is one plain constant with its unit in its
//! name or its type. A constant of a protocol (a nonce's length, a header's name) stays in the module that speaks the protocol, and a
//! value of a deployment (a host, a region, a deadline an operator sets) is a setting with no default; neither is written here.

use std::time::Duration;

/// The most bytes a fact's text or bytes value holds: 1 MiB, written once for both.
pub const FACT_VALUE_BYTES: usize = 1_048_576;

/// The longest custom key of an act, in bytes.
pub const CUSTOM_KEY_BYTES: u8 = 255;

/// The most paths one act moves value by; how it was measured is told in `transaction::ceiling`, as for the three below.
pub const ACT_PATHS: usize = 200;
/// The most facts one act states.
pub const ACT_FACTS: usize = 500;
/// The most memberships one act asks.
pub const ACT_MEMBERSHIPS: usize = 200;
/// The most units one act begins.
pub const ACT_STARTS: usize = 500;

/// The calendar months from the act that deprecates a kind to the kind's end, unless the developer moves the end by an act of its own
/// (founder, 2026-12-29: "both. we set a 3 month window and dev can extend or shorten it.").
pub const KIND_DEPRECATION_MONTHS: i64 = 3;

/// The most calls one below another a chain of operation kinds holds.
pub const CALL_DEPTH: usize = 8;

/// The longest request head the gateway reads, in bytes.
pub const GATEWAY_HEAD_BYTES: usize = 16_384;
/// The bytes the gateway asks of a client at one read of its request head.
pub const GATEWAY_READ_BYTES: usize = 4_096;
/// The connections one pool of the plane's ledger and address database holds at most.
pub const PLANE_DATABASE_CONNECTIONS: u32 = 4;

/// The longest request body the control plane reads, in bytes: an order is a few hundred.
pub const PLANE_BODY_BYTES: usize = 65_536;
/// The root volume of a host the fleet grows, in GiB: the founder's 60 GB gp3 disk (2026-12-14).
pub const GROWN_HOST_VOLUME_GIB: i32 = 60;

/// How long one webhook delivery may take, from the resolution of the endpoint's name to its answer's status.
pub const WEBHOOK_DELIVERY_DEADLINE: Duration = Duration::from_secs(15);
/// How long a connection the gate has handed to a product may carry nothing before the product's use clock is moved again: below the
/// idle window a host judges (`SREG_IDLE_MS`, 20 s in production), so a product the gate is serving is never paused under its connection.
pub const GATE_USE_MOVED_EVERY: Duration = Duration::from_secs(1);
/// How often a host samples each product's cgroup CPU counter for its usage tables.
pub const USAGE_SAMPLE_EVERY: Duration = Duration::from_secs(10);
/// How long a host's connection to a product's usage tables stays open with nothing to write: a product's connections are its engines'
/// (`control::budget::PRODUCT_CONNECTIONS`), so the host holds none it is not using.
pub const USAGE_CONNECTION_IDLE: Duration = Duration::from_secs(2);
/// How long a restore waits between two looks at a server that replays its log.
pub const RESTORE_LOOK_EVERY: Duration = Duration::from_millis(250);

/// The longest request body the portal reads, in bytes: a page is asked for by its path, and its request carries none that is used.
pub const PORTAL_BODY_BYTES: usize = 65_536;
/// How many times the portal asks for a project's declaring act while the sealer has not signed the project's chain.
pub const PORTAL_DECLARING_ASKS: u32 = 120;
/// How long the portal waits between two of those asks: with `PORTAL_DECLARING_ASKS`, a minute, as the front's own sealer test waits.
pub const PORTAL_DECLARING_WAIT: Duration = Duration::from_millis(500);

// The engine's writer of a wall, its clock and its reads.

/// The most connections, and so writer tasks, one wall's writer sends its batches on.
pub const WALL_WRITER_CONNECTIONS: usize = 8;
/// The most acts one database transaction of a wall's writer holds (docs/design.md, section 8: "The engine commits several acts in one
/// database transaction, one disk sync").
pub const WALL_BATCH_ACTS: usize = 64;
/// The most batches of one wall in flight at once: the commits of the batches are in order and each waits for the disk, so a batch sent
/// while one is committing and one waits behind it would only be a smaller batch; the commands that come meanwhile wait for the next
/// batch and go together, which is the group commit of the database done by the writer.
pub const WALL_BATCHES_IN_FLIGHT: usize = 4;
/// The most commands that wait in a wall's channel before a caller waits to send.
pub const WALL_WAITING_COMMANDS: usize = 1_024;
/// How long a writer task keeps its connection after its last batch before it gives it back to the pool: a wall that is written to
/// goes on without taking a connection again (the pool tests a connection it hands out, a round trip), and an idle wall holds none.
pub const WALL_WRITER_LINGER: Duration = Duration::from_millis(50);
/// How long the task that reads the database's time keeps its connection after its last reading before it gives it back to the pool.
pub const WALL_TIME_LINGER: Duration = Duration::from_millis(50);
/// How long that task, holding no connection, waits for an ask before it looks whether any handle is left.
pub const WALL_TIME_IDLE_WAIT: Duration = Duration::from_secs(1);
/// How long the counts of unproven attempts wait for a batch that writes an act before the timer writes them (Decided 2026-11-15c:
/// "on a timer of one minute when no batch comes").
pub const ATTEMPTS_WRITE_WAIT: Duration = Duration::from_secs(60);
/// How long a writer that holds a scheduled kind waits for a command before it looks at the wall's clock for a due time.
pub const DUE_LOOK_WAIT: Duration = Duration::from_millis(100);
/// The most due times one kind has started by one look at the clock: a wall that was stopped for long catches up over several.
pub const DUE_TIMES_PER_LOOK: usize = 64;
/// The most transactions one read of their times names in a statement: Postgres binds at most 65,535 values in a statement.
pub const TRANSACTIONS_PER_READ: usize = 1_000;

// The engine's writer connections, its login verifiers and its carried versions.

/// The most batches that wait in the inbox of one connection of a wall's writer.
pub const WALL_CONNECTION_INBOX_BATCHES: usize = 2;
/// The most reports of ended batches the decider's channel holds for each connection of a wall's writer.
pub const WALL_CONNECTION_REPORTS: usize = 2;
/// The rounds of a product login's SCRAM verifier: PostgreSQL's own default (`scram_iterations`).
pub const LOGIN_VERIFIER_ROUNDS: u32 = 4_096;
/// The most a carried version number states.
pub const CARRIED_VERSION_MOST: i64 = 1_000_000_000;

// The host program: its gate, its connections, its webhook schedule, its backups and the amounts of each plan.

/// The longest request head the host's gate buffers, in bytes.
pub const GATE_HEAD_BYTES: usize = 65_536;
/// The seconds the gate asks a client to wait before it asks again, its `Retry-After`.
pub const GATE_RETRY_AFTER_SECONDS: u64 = 1;
/// The restarts of a product that make a repeat: two failed starts restore the unit twice, so the third start pauses the free products.
pub const CRASH_RESTARTS_TO_PAUSE: u32 = 2;

/// The most connections a webhook courier holds to its product's keys database.
pub const COURIER_KEYS_CONNECTIONS: u32 = 2;
/// The most connections a webhook courier holds to its product's sandbox database.
pub const COURIER_SANDBOX_CONNECTIONS: u32 = 2;
/// The most connections a webhook courier holds to its product's live database.
pub const COURIER_LIVE_CONNECTIONS: u32 = 2;
/// The most connections a prover holds to its product's keys database.
pub const PROVER_KEYS_CONNECTIONS: u32 = 2;
/// The most connections a prover holds to its product's sandbox database.
pub const PROVER_SANDBOX_CONNECTIONS: u32 = 2;
/// The most connections a prover holds to its product's live database.
pub const PROVER_LIVE_CONNECTIONS: u32 = 2;
/// The most connections the host holds to the usage table of a product's sandbox database.
pub const USAGE_SANDBOX_CONNECTIONS: u32 = 1;
/// The most connections the host holds to the usage table of a product's live database.
pub const USAGE_LIVE_CONNECTIONS: u32 = 1;
/// The connections the host holds to the secrets database: one read at each start of a product, one write when it is made.
pub const SECRETS_CONNECTIONS: u32 = 2;
/// The connections the check of a restored product holds to each of its databases.
pub const RESTORE_CHECK_CONNECTIONS: u32 = 4;

/// The sealed heads a wall's webhook loop may have waiting before the courier waits on it.
pub const WEBHOOK_WAITING_HEADS: usize = 64;
/// The first wait after the first attempt of a delivery, in minutes; each wait after it doubles up to
/// `WEBHOOK_LAST_DOUBLED_WAIT_MINUTES` (ADR 0014, founder, 2026-12-15: "A").
pub const WEBHOOK_FIRST_WAIT_MINUTES: i64 = 1;
/// The last doubled wait of a delivery, in minutes; every wait after it is `WEBHOOK_STEADY_WAIT_MINUTES`.
pub const WEBHOOK_LAST_DOUBLED_WAIT_MINUTES: i64 = 64;
/// The wait after the doubled waits of a delivery, in minutes: 2 hours.
pub const WEBHOOK_STEADY_WAIT_MINUTES: i64 = 120;
/// How long after the first attempt of a delivery an attempt may start, in minutes: 24 hours.
pub const WEBHOOK_ATTEMPTS_WINDOW_MINUTES: i64 = 1_440;
/// Failed attempts in a row that disable an endpoint (ADR 0014; founder, 2026-12-15: "20 missed. approved", and "B, user may enable
/// webhook after fixing" to which counts as one miss: one failed attempt).
pub const WEBHOOK_MISSES_TO_DISABLE: u8 = 20;

/// The minutes a restore may take (ruling R16: RTO 15 minutes).
pub const RESTORE_TARGET_MINUTES: i64 = 15;
/// The longest message read of a server's log, in bytes: a message holds at most 128 kB of the log (Postgres's `MAX_SEND_SIZE`), and no
/// answer read beside it is longer.
pub const BACKUP_MESSAGE_BYTES: usize = 1_048_576;
/// The days the log and a nightly snapshot are locked: 35 days, and one more, since the first of those days is restored from the snapshot
/// before it (founder, 2026-11-09, R5: backups 35 days point in time plus one monthly snapshot kept 12 months).
pub const BACKUP_WINDOW_DAYS: u32 = 36;
/// The days a month's first snapshot is locked: 12 months (the same ruling).
pub const BACKUP_MONTHLY_DAYS: u32 = 366;

/// The `max_connections` a free product's own Postgres server admits (founder, 2026-12-22: "ok. 45", founder-rulings.md#cell-and-scale).
pub const FREE_SERVER_CONNECTIONS: u32 = 45;
/// The `max_connections` of a Small product's own server, as Supabase's Micro (supabase.com/docs/guides/platform/compute-and-disk, read
/// 2026-12-22).
pub const SMALL_SERVER_CONNECTIONS: u32 = 60;
/// The `max_connections` of a Medium product's own server.
pub const MEDIUM_SERVER_CONNECTIONS: u32 = 90;
/// The `max_connections` of a Large product's own server.
pub const LARGE_SERVER_CONNECTIONS: u32 = 120;

/// The database bytes of a free product: what Free includes and the hard cap at it, one number.
pub const FREE_DATABASE_BYTES: u64 = 500 * crate::bytes::MIB;
/// The bytes a free product's files may hold: 1 GiB (the unit of "MB" and "GB" is the founder's to rule: proposal question 3).
pub const FREE_FILES_BYTES: u64 = crate::bytes::GIB;
/// The egress bytes of a free product a month: included and the hard cap at one number.
pub const FREE_EGRESS_BYTES: u64 = 5 * crate::bytes::GIB;
/// The most active products a free organization holds.
pub const FREE_ACTIVE_PRODUCTS: u64 = 2;
/// The database bytes included per Pro product each month.
pub const PRO_DATABASE_BYTES: u64 = 8 * crate::bytes::GIB;
/// The egress bytes a month included for all the products of a Pro organization together (founder, 2026-12-22: "100 is correct",
/// founder-rulings.md#cell-and-scale).
pub const PRO_EGRESS_BYTES: u64 = 100 * crate::bytes::GIB;

// The tries of a thing that failed (`crate::retry`).

/// How many logins in a row a restore tries of a restored server that runs and is not reached: with `RESTORE_LOOK_EVERY`, 30 seconds.
pub const RESTORE_UNREACHED_LOOKS: u32 = 120;
/// How many times a request to AWS is sent, the first included.
pub const AWS_REQUEST_TRIES: u32 = 3;
/// How long an ask for a connection of a pool may take, the tries of a server that starts up or is full included.
pub const DATABASE_CONNECTION_WAIT: Duration = Duration::from_secs(30);

// The front, the sealer and the command line.

/// The longest request body the front reads, in bytes.
pub const FRONT_BODY_BYTES: usize = 1_048_576;
/// How far a claim's time may stand from the front's (ADR 0005 section 5: at most 60 seconds old).
pub const CLAIM_TIME_WINDOW: Duration = Duration::from_secs(60);
/// How long a claimed operation stands under its operation key before the engine's owner marks it unknown: 60 seconds, the same
/// window as a claim's age. The design docs do not settle the operation claim's expiry; this constant is its one home and the
/// number is reported as a design point for the founder to rule.
pub const OPERATION_CLAIM_WINDOW_MICROS: i64 = 60 * crate::time::MICROS_PER_SECOND;
/// The most entries one page of any list holds, and the page's size when a request names none.
pub const PAGE_ENTRIES: u8 = 100;
/// How many environments a page of the platform's operations holds when a request names no limit.
pub const OPERATIONS_PAGE_ENVIRONMENTS: usize = 20;
/// The agents the platform's operations list of one environment, those with the most acts.
pub const OPERATIONS_AGENTS: usize = 100;
/// The most acts one statement of the platform's operations reads: what the front holds of a wall's record at a time, and the values a
/// statement binds (Postgres binds at most 65,535).
pub const OPERATIONS_ACTS_PER_READ: usize = 5_000;
/// The rows one insert of a wall's export carries at most: a large wall's rows are written over as many inserts as they need, none left
/// out.
pub const EXPORT_INSERT_ROWS: usize = 500;

/// The characters of a client's name that are kept.
pub const TELEMETRY_CLIENT_CHARACTERS: usize = 128;
/// The characters of a method that are kept: a request no route reads may name any method.
pub const TELEMETRY_METHOD_CHARACTERS: usize = 16;
/// The latest requests of a wall and route whose latencies the percentiles are taken over.
pub const TELEMETRY_LATENCIES: usize = 1_024;
/// The latest entries of a wall a telemetry read shows: the lines the request log's read takes, and the requests no proof proved the
/// memory keeps.
pub const TELEMETRY_LOG_ENTRIES: usize = 256;
/// The client names a wall counts apart; the requests of any further name are counted as beyond.
pub const TELEMETRY_CLIENTS: usize = 64;

/// How long one document of a trusted issuer may take, from the name's resolution to the last byte.
pub const ISSUER_DOCUMENT_DEADLINE: Duration = Duration::from_secs(5);
/// The longest document of a trusted issuer read, in bytes.
pub const ISSUER_DOCUMENT_BYTES: usize = 262_144;
/// How long an issuer's answer is held before it is asked again: an issuer that turns a key out is followed within it, and one issuer is
/// asked at most once in it, however many sign-ins name it.
pub const ISSUER_KEYS_HELD: Duration = Duration::from_secs(60);

/// How long a client of an HTTP server of the engine's own (the front, the control plane, the portal) has to send a request whole.
pub const SERVER_READ_DEADLINE: Duration = Duration::from_secs(20);
/// How long a connection to such a server may carry nothing: longer than the 125 seconds Cloudflare waits for an answer (ADR 0005, "The
/// web address of a product").
pub const SERVER_CONNECTION_IDLE: Duration = Duration::from_secs(130);
/// How long such a server waits after an `accept` that failed.
pub const SERVER_ACCEPT_PAUSE: Duration = Duration::from_millis(100);
/// The open connections such a server holds at most.
pub const SERVER_CONNECTIONS: usize = 2_048;

/// The most connections the front holds to its product's keys database.
pub const FRONT_KEYS_CONNECTIONS: u32 = 2;
/// The most connections the front holds to its product's sandbox database (row 151).
pub const FRONT_SANDBOX_CONNECTIONS: u32 = 2;
/// The connections the front holds to its product's live database when no host states it.
pub const FRONT_LIVE_CONNECTIONS: u32 = 8;
/// The most connections the front holds to the database of one replay.
pub const REPLAY_CONNECTIONS: u32 = 2;
/// The most connections the sealer holds to its product's keys database.
pub const SEALER_KEYS_CONNECTIONS: u32 = 2;
/// The most connections the sealer holds to its product's sandbox database.
pub const SEALER_SANDBOX_CONNECTIONS: u32 = 2;
/// The most connections the sealer holds to its product's live database.
pub const SEALER_LIVE_CONNECTIONS: u32 = 2;

/// How many calls of the deploy route one run of the command line makes: the steps of one deploy are a project's facts, its kinds, the
/// wall's facts and its moves, each asked by the answer before it.
pub const DEPLOY_CALLS: usize = 8;

// The front's process, and what a server says to a client it has no room for.

/// The stack of each worker thread of the front's runtime, in bytes: 32 MiB, which holds the future of one request.
pub const FRONT_STACK_BYTES: usize = 33_554_432;
/// How long a client is asked to wait before it comes again, by a server that holds as many connections as it admits (`retry-after`, whole
/// seconds).
pub const SERVER_FULL_RETRY: Duration = Duration::from_secs(1);
