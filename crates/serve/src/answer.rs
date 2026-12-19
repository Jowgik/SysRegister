//! The answer to one request, recorded in the telemetry.

use crate::front::Front;
use crate::listen::Unread;
use crate::reply::Reply;
use crate::telemetry;
use contract::refusal::Refusal;
use hyper::body::Incoming;
use hyper::header::USER_AGENT;
use hyper::http::request::Parts;
use hyper::{Request, Response};

impl Front {
    /// The answer to one request: its reply, or its refusal with the code and the status of its class, recorded in the telemetry
    /// (`Front::respond`).
    pub async fn answer(&self, request: Request<Incoming>) -> Response<String> {
        let mut seen = telemetry::Seen::began(request.method().as_str(), request.uri().path(), request.headers().get(USER_AGENT));
        let reply = self.route(request, &mut seen).await;
        self.respond(seen, reply).await
    }

    /// The answer to one request whose body the one listener already read (`serve::listen`), recorded in the telemetry
    /// (`Front::respond`): its time runs from the body read whole to its reply.
    pub async fn answer_read(&self, request: Request<Result<Vec<u8>, Unread>>) -> Response<String> {
        let mut seen = telemetry::Seen::began(request.method().as_str(), request.uri().path(), request.headers().get(USER_AGENT));
        let reply = match self.parsed_read(request).await {
            Ok(parsed) => self.entered(parsed, &mut seen).await,
            Err(refusal) => Err(refusal),
        };
        self.respond(seen, reply).await
    }

    /// The answer to one request whose body did not come within the read deadline (`serve::listen`): refused `BodySlow`, recorded in the
    /// telemetry (`Front::respond`) as a timeout of its route. Nothing of it was proven, so it is of no wall.
    pub async fn answer_late(&self, head: Parts) -> Response<String> {
        let seen = telemetry::Seen::began(head.method.as_str(), head.uri.path(), head.headers.get(USER_AGENT));
        self.respond(seen, Err(Refusal::BodySlow)).await
    }

    /// The request read, then entered: counted, then served. The read holds the request as data, never a future, so this frame
    /// holds no route's future and the stack a request spends is the serving's alone.
    async fn route(&self, request: Request<Incoming>, seen: &mut telemetry::Seen) -> Result<Reply, Refusal> {
        let parsed = self.parsed(request).await?;
        self.entered(parsed, seen).await
    }
}
