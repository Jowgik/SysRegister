//! The serving of every connection of a listener.

use super::Listening;
use super::arrived::Arrived;
use super::connection::{connection, slow};
use super::connections::Connections;
use super::turned_away::turned_away;
use super::unread::Unread;
use crate::error_stream::named;
use hyper::http::request::Parts;
use hyper::{Request, Response};
use std::convert::Infallible;
use std::future::Future;

/// `serve_late` for a server that answers nothing of its own to a body that did not come within the read deadline: a bare 408.
pub async fn serve<A, F>(listening: Listening, longest: usize, answer: A) -> Infallible
where
    A: Fn(Request<Result<Vec<u8>, Unread>>) -> F + Clone + Send + 'static,
    F: Future<Output = Response<String>> + Send,
{
    serve_late(listening, longest, answer, |_head| std::future::ready(slow())).await
}

/// Every connection of `listening` served over HTTP on its own task, each request answered by `answer` with its body, of at most `longest`
/// bytes, read whole, and by `late` when its body did not come within the read deadline. A connection that failed is written to the error
/// stream by its own task, and one that was lost by the loop's `Connections`. It runs for ever.
pub async fn serve_late<A, F, L, G>(listening: Listening, longest: usize, answer: A, late: L) -> Infallible
where
    A: Fn(Request<Result<Vec<u8>, Unread>>) -> F + Clone + Send + 'static,
    F: Future<Output = Response<String>> + Send,
    L: Fn(Parts) -> G + Clone + Send + 'static,
    G: Future<Output = Response<String>> + Send,
{
    let mut connections = Connections::of(listening.whose.clone());
    loop {
        let arrived = connections.next(&listening).await;
        let (answer, late, limits, whose) = (answer.clone(), late.clone(), listening.limits.clone(), listening.whose.clone());
        connections.hold(async move {
            let served = match arrived {
                Arrived::Full(stream) => turned_away(stream, limits).await,
                Arrived::Admitted(stream, place) => {
                    let _place = place;
                    connection(stream, limits, longest, answer, late).await
                }
            };
            if let Err(unserved) = served {
                named(format_args!("{whose}: connection not served: {unserved:?}"));
            }
        });
    }
}
