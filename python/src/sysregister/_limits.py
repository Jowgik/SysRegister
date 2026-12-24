"""The SDK's one place for its own waits, counts and bounds.

A byte width lives in `_sizes`; a limit published under a module's own name (`names.LONGEST`, `query.MOST_PER_PAGE`) is read there under it.
"""

from __future__ import annotations

MILLIS_PER_SECOND = 1000.0
MICROS_PER_MILLI = 1000
NANOS_PER_MILLI = 1_000_000

COLD_START_DEFAULT_MS = 15_000.0
"""The whole wait for a paused product to wake, when neither the caller nor `SREG_COLD_START_MS` names one."""

WAKE_FIRST_WAIT_MS = 1000.0
"""The first wait between two asks of a waking product; each later one is twice the one before it."""

WAKE_HINT_SECONDS = 1.0
"""The seconds waited on a waking answer that names none it can use."""

WAKE_HINT_MOST_SECONDS = 5.0
"""The most seconds one Retry-After is followed for."""

SEALER_INTERVAL_SECONDS = 1.0
"""The pause between two calls that wait for the sealer, when the caller names none."""

SEALER_TIMEOUT_SECONDS = 60.0
"""The whole wait for the sealer, when the caller names none."""

NAME_LONGEST = 64
"""The longest a fact's or a currency's name may be, in characters (crates/front/src/names.rs)."""
