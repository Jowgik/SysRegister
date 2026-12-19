//! Is the answer that shows a wall's usage.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// The period a wall's usage meters cover: the current UTC calendar month.
    UsagePeriodAnswer {
        start: String => Kind::Text("ISO 8601 UTC time: the start of the current UTC calendar month"),
        end: String => Kind::Text("ISO 8601 UTC time: the read's time"),
    }

    /// One usage meter whose value is a number of bytes, seconds or counts, or null while none is measured.
    UsageMeterAnswer {
        value: Option<serde_json::Number> => Kind::OptionalNumber("the measured number in the meter's unit; null when the meter is pending or unknown"),
        unit: String => Kind::Text("the unit: bytes, seconds or count"),
        status: String => Kind::Text("measured when the value is a measured counter, pending when its roll-up has not finished, unknown when no counter exists"),
        source: String => Kind::Text("where the meter's counter comes from"),
        measured_at as "measuredAt": String => Kind::Text("ISO 8601 UTC time of the read"),
    }

    /// One usage meter whose value is a time, or null when there is none.
    UsageTimeAnswer {
        value: Option<String> => Kind::OptionalText("ISO 8601 UTC time of the event; null when there is none"),
        unit: String => Kind::Text("the unit: time"),
        status: String => Kind::Text("measured when the value is a measured time, pending when its roll-up has not finished, unknown when no counter exists"),
        source: String => Kind::Text("where the meter's counter comes from"),
        measured_at as "measuredAt": String => Kind::Text("ISO 8601 UTC time of the read"),
    }

    /// One UTC day of the usage period: its span and the ledger's meters folded over it alone, each as its period meter is (ADR 0008).
    UsageDayAnswer {
        start: String => Kind::Text("ISO 8601 UTC time: the day's UTC midnight, or the period's start for its first day"),
        end: String => Kind::Text("ISO 8601 UTC time: the next UTC midnight, or the read's time for the period's last day"),
        awake_seconds as "awakeSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        paused_seconds as "pausedSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        cpu_seconds as "cpuSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        egress_bytes as "egressBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        inbound_bytes as "inboundBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        reads: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        acts: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        writes: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        head_store_bytes as "headStoreBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        requests: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        client_errors as "clientErrors": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        server_errors as "serverErrors": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/usage`: the wall's usage in its current UTC calendar month, each meter an object that never reports zero
    /// for a missing counter (ADR 0008), and the month's per-day history folded from the same ledger.
    UsageAnswer {
        period: UsagePeriodAnswer => Kind::Object(UsagePeriodAnswer::schema),
        database_bytes as "databaseBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        awake_seconds as "awakeSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        paused_seconds as "pausedSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        last_wake_at as "lastWakeAt": UsageTimeAnswer => Kind::Object(UsageTimeAnswer::schema),
        last_pause_at as "lastPauseAt": UsageTimeAnswer => Kind::Object(UsageTimeAnswer::schema),
        cpu_seconds as "cpuSeconds": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        egress_bytes as "egressBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        reads: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        acts: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        writes: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        monthly_active_users as "monthlyActiveUsers": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        head_store_bytes as "headStoreBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        inbound_bytes as "inboundBytes": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        days: Vec<UsageDayAnswer> => Kind::List(UsageDayAnswer::schema),
        requests: UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        client_errors as "clientErrors": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
        server_errors as "serverErrors": UsageMeterAnswer => Kind::Object(UsageMeterAnswer::schema),
    }
}
