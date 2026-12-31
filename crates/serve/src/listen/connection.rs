//! The serving of one connection over HTTP.

use super::limits::Limits;
use super::taking::Taking;
use super::unread::Unread;
use super::unserved::Unserved;
use super::whole::whole;
use contract::refusal::Refusal;
use hyper::body::Incoming;
use hyper::header::{CONNECTION, HeaderValue};
use hyper::http::request::Parts;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::convert::Infallible;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::net::TcpStream;

/// The answer to a request whose body was not sent within the read deadline, of a server that has none of its own: a bare 408.
pub(super) fn slow() -> Response<String> {
    let mut response = Response::new(String::new());
    *response.status_mut() = Refusal::BodySlow.status();
    response
}

/// `response` with the word that its connection is closed after it: the rest of a body that came too slowly is not waited for.
fn closing(mut response: Response<String>) -> Response<String> {
    let _previous = response.headers_mut().insert(CONNECTION, HeaderValue::from_static("close"));
    response
}

/// One connection served over HTTP/1.1 until it ends: its first byte within the read deadline, each head within the idle time, each body,
/// of at most `longest` bytes, within the read deadline, and each write of an answer taken within the idle time. `answer` is given the request with its body, and takes the time it takes; `late`
/// is given the head of a request whose body did not come within the deadline, and its connection is closed after the answer.
pub(super) async fn connection<A, F, L, G>(stream: TcpStream, limits: Limits, longest: usize, answer: A, late: L) -> Result<(), Unserved>
where
    A: Fn(Request<Result<Vec<u8>, Unread>>) -> F + Clone + Send + 'static,
    F: Future<Output = Response<String>> + Send,
    L: Fn(Parts) -> G + Clone + Send + 'static,
    G: Future<Output = Response<String>> + Send,
{
    tokio::time::timeout(limits.read, stream.readable()).await.map_err(|_elapsed| Unserved::Silent)?.map_err(Unserved::Socket)?;
    let service = service_fn(move |request: Request<Incoming>| {
        let (answer, late) = (answer.clone(), late.clone());
        async move {
            let (head, incoming) = request.into_parts();
            Ok::<_, Infallible>(match tokio::time::timeout(limits.read, whole(incoming, longest)).await {
                Ok(body) => answer(Request::from_parts(head, body)).await,
                Err(_elapsed) => closing(late(head).await),
            })
        }
    });
    let untaken = AtomicBool::new(false);
    let taking = TokioIo::new(Taking::new(stream, limits.idle, &untaken));
    let served = http1::Builder::new().timer(TokioTimer::new()).header_read_timeout(limits.idle).serve_connection(taking, service).await;
    served.map_err(|failed| if untaken.load(Ordering::Relaxed) { Unserved::Untaken } else { Unserved::Failed(failed) })
}
