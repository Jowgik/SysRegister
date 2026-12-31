//! A reply written as the HTTP response to its request.

use crate::reply::Reply;
use contract::refusal::{Answered, Refusal};
use hyper::Response;
use hyper::header::{CONTENT_TYPE, HeaderValue};

/// The reply written as the answer to one request: its status and its JSON, or its refusal's.
pub(crate) fn shown(reply: Result<Reply, Refusal>) -> Response<String> {
    let reply = match reply {
        Ok(reply) => reply,
        Err(refusal) => Reply { answered: Answered::Refused(refusal.class()), body: refusal.shown() },
    };
    let mut response = Response::new(reply.body.to_string());
    *response.status_mut() = reply.answered.status();
    let _previous = response.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}
