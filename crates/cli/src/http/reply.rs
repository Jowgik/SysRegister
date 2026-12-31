//! One reply of a server.

use crate::Failure;
use crate::http::unanswered::{How, Illegible, Refusing, Served};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The status of an answer that is no refusal.
const ANSWERED: u16 = 200;

/// One reply: its status and its JSON.
#[derive(Debug)]
pub struct Reply {
    pub(super) status: u16,
    pub(super) body: Value,
}

impl Reply {
    /// The HTTP status.
    #[must_use]
    pub const fn status(&self) -> u16 {
        self.status
    }

    /// The JSON body.
    #[must_use]
    pub const fn body(&self) -> &Value {
        &self.body
    }

    /// The JSON body, taken.
    #[must_use]
    pub fn into_body(self) -> Value {
        self.body
    }

    /// The reply as the refusal of the server `served`.
    pub(crate) fn refusing(self, served: Served) -> Failure {
        Failure::FrontRefused(Refusing { served, reply: self.body })
    }

    /// The JSON body read as `T`, what the route of the server `served` answers. The failure names the status alone: a body may carry
    /// a secret.
    ///
    /// # Errors
    /// `FrontReplyUnread` for a body of another shape.
    pub(crate) fn read<T: DeserializeOwned>(self, served: Served) -> Result<T, Failure> {
        let status = self.status;
        serde_json::from_value(self.body).map_err(|_of_no_route| Failure::FrontReplyUnread(Illegible { served, how: How::OfNoRoute(status) }))
    }

    /// The answer of a route of the server `served` that answers 200 with a `T`.
    ///
    /// # Errors
    /// `FrontRefused` for any other status; as `read`.
    pub(crate) fn taken<T: DeserializeOwned>(self, served: Served) -> Result<T, Failure> {
        if self.status == ANSWERED { self.read(served) } else { Err(self.refusing(served)) }
    }
}
