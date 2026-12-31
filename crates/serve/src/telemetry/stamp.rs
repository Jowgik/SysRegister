//! A request's id, stamped on its reply.

use crate::error_stream::named;
use base::id::Uuid;
use hyper::Response;
use hyper::header::HeaderValue;

/// The header a reply carries its request's id in.
pub const REQUEST_HEADER: &str = "jowgik-request";

/// `reply` written with its request's id in `REQUEST_HEADER`. An id whose text is no header value is written to the error stream and
/// the reply stands.
pub(super) fn stamped(mut response: Response<String>, id: Uuid) -> Response<String> {
    match HeaderValue::try_from(id.to_string()) {
        Ok(value) => {
            let _previous = response.headers_mut().insert(REQUEST_HEADER, value);
        }
        // Non-fatal: the reply is the engine's outcome, and the header only names its line in the log.
        Err(refused) => named(format_args!("telemetry: the request id {id} is no header value: {refused}")),
    }
    response
}
