// The SDK's one place for its own waits, counts and bounds. A protocol size in bytes lives in sizes.ts; a limit the front publishes under an
// exported name stays beside that name (query.ts `MOST_PER_PAGE`). Internal: index.ts does not export it.

export const MILLIS_PER_SECOND = 1000;
export const MICROS_PER_MILLI = 1000n;

/** The whole wait for a paused product to wake, when neither the caller nor `SREG_COLD_START_MS` names one. */
export const COLD_START_DEFAULT_MS = 1_000;

/** The first wait between two asks of a waking product; each later one is twice the one before it. */
export const WAKE_FIRST_WAIT_MS = 1000;

/** The seconds waited on a waking answer that names none it can use. */
export const WAKE_HINT_SECONDS = 1;

/** The most seconds one Retry-After is followed for. */
export const WAKE_HINT_MOST_SECONDS = 5;

/** How many calls of the deploy route one deploy makes: a project's facts, its kinds, the wall's facts, its moves and the kinds it deprecates, each asked by the answer before it, and the ends the developer moves. */
export const DEPLOY_CALLS = 8;

/** The pause between two calls of a deploy that waits for the sealer, when the caller names none. */
export const DEPLOY_INTERVAL_MS = 1000;

/** The whole wait of a deploy for the sealer, when the caller names none. */
export const DEPLOY_TIMEOUT_MS = 60_000;

/** The longest a fact's or a currency's name may be, in characters (crates/front/src/names.rs). */
export const NAME_LONGEST = 64;

/** The least and the most whole number the engine holds (i64). */
export const I64_LEAST = -(2n ** 63n);
export const I64_MOST = 2n ** 63n - 1n;
