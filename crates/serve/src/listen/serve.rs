//! The serving of every connection of a listener.

use super::Listening;
use super::arrived::Arrived;
use super::connection::{connection, slow};
use super::turned_away::turned_away;
use super::unread::Unread;
use hyper::http::request::Parts;
use hyper::{Request, Response};
use std::convert::Infallible;
use std::future::Future;
use tokio::task::JoinSet;

/// `serve_late` for a server that answers nothing of its own to a body that did not come within the read deadline: a bare 408.
pub async fn serve<A, F>(listening: Listening, longest: usize, answer: A) -> Infallible
where
    A: Fn(Request<Result<Vec<u8>, Unread>>) -> F + Clone + Send + 'static,
    F: Future<Output = Response<String>> + Send,
{
    serve_late(listening, longest, answer, |_head| std::future::ready(slow())).await
}

/// Every connection of `listening` served over HTTP on its own task, each request answered by `answer` with its body, of at most `longest`
/// bytes, read whole, and by `late` when its body did not come within the read deadline. Each task's end is read back by this loop, and one
/// that failed is written to the error stream. It runs for ever.
pub async fn serve_late<A, F, L, G>(listening: Listening, longest: usize, answer: A, late: L) -> Infallible
where
    A: Fn(Request<Result<Vec<u8>, Unread>>) -> F + Clone + Send + 'static,
    F: Future<Output = Response<String>> + Send,
    L: Fn(Parts) -> G + Clone + Send + 'static,
    G: Future<Output = Response<String>> + Send,
{
    let mut connections = JoinSet::new();
    loop {
        let arrived = listening.next().await;
        let (answer, late, limits) = (answer.clone(), late.clone(), listening.limits.clone());
        let _connection = connections.spawn(async move {
            match arrived {
                Arrived::Full(stream) => turned_away(stream, limits).await,
                Arrived::Admitted(stream, place) => {
                    let _place = place;
                    connection(stream, limits, longest, answer, late).await
                }
            }
        });
        while let Some(ended) = connections.try_join_next() {
            match ended {
                Ok(Ok(())) => {}
                Ok(Err(unserved)) => eprintln!("{}: connection not served: {unserved:?}", listening.whose),
                Err(lost) => eprintln!("{}: connection lost: {lost:?}", listening.whose),
            }
        }
    }
}
