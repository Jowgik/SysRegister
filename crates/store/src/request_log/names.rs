//! The names the request log is written with.

use sea_query::Iden;
use crate::stored::shared;

/// The names of the request log's columns, and of its key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RequestColumn {
    /// The table itself.
    Table,
    /// The wall the request's proof proved.
    Wall,
    /// The database's time the line was kept at.
    At,
    /// The request's id, which its reply carried.
    Request,
    /// The key the proof proved with.
    KeyId,
    /// The request's method.
    Method,
    /// The route that read the request, as the listing names it.
    Route,
    /// The reply's HTTP status.
    Status,
    /// How long the front took, in microseconds.
    Took,
    /// The agent the proof proved.
    Agent,
    /// What the request's `user-agent` header held: its word (`Client::sent`).
    Sent,
    /// The header's text, when it was sent as text.
    Client,
    /// The key's requests in the second, this one counted; absent when the key had made its limit.
    Count,
    /// Requests a second the key's environment allows; zero when it states no limit (`Used::Unlimited`).
    Limit,
    /// The key of the table: the wall, then the time, the request and the key, so a wall's latest lines are read in its order.
    Key,
}

impl Iden for RequestColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Unsealed::RequestLog.name(),
            Self::Wall => shared::WALL,
            Self::At => "answered_at",
            Self::Request => "request_id",
            Self::KeyId => "key_id",
            Self::Method => "method",
            Self::Route => "route",
            Self::Status => "status",
            Self::Took => "took",
            Self::Agent => "agent",
            Self::Sent => "client_sent",
            Self::Client => "client",
            Self::Count => "second_count",
            Self::Limit => "second_limit",
            Self::Key => "request_log_key",
        }
    }
}
