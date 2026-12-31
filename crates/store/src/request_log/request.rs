//! What the front saw of one request a proof proved.

use crate::request_log::head::Head;
use crate::request_log::used::Used;
use base::id::Uuid;

/// What the front saw of one request a proof proved: a line of the request log but for its wall and its time, which the engine gives
/// it when it keeps it (`RequestLine::of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    id: Uuid,
    head: Head,
    status: u16,
    took: i64,
    agent: Uuid,
    key: Uuid,
    used: Used,
}

impl Request {
    /// The request `id`, whose reply carried that id, with its `head`, answered with `status` after `took` microseconds, proven for
    /// `agent` by `key`, which made `used` of its limit in its second.
    #[must_use]
    pub const fn of(id: Uuid, head: Head, status: u16, took: i64, agent: Uuid, key: Uuid, used: Used) -> Self {
        Self { id, head, status, took, agent, key, used }
    }

    /// The request's id, which its reply carried.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// What the front read of the request's head.
    #[must_use]
    pub const fn head(&self) -> &Head {
        &self.head
    }

    /// The reply's HTTP status.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// How long the front took to answer it, in microseconds.
    #[must_use]
    pub const fn took(&self) -> i64 {
        self.took
    }

    /// The agent the proof proved.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The key the proof proved with.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The use of the key's limit in its second.
    #[must_use]
    pub const fn used(&self) -> &Used {
        &self.used
    }
}
