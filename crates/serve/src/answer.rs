//! The answer to one request, recorded in the telemetry.

use crate::body::BODY_LONGEST;
use crate::cors;
use crate::error_stream::named;
use crate::front::Front;
use crate::listen::{Unread, whole};
use crate::route::{PRODUCT_HEADER, Route, door::{self, Door}};
use crate::telemetry;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::path_id;
use hyper::body::Incoming;
use hyper::header::USER_AGENT;
use hyper::http::request::Parts;
use hyper::{Request, Response};

impl Front {
    /// The answer to one request of a server that did not read its body: the body read whole as the one listener reads it
    /// (`serve::listen`), then answered by `answer_read`.
    pub async fn answer(&self, request: Request<Incoming>) -> Response<String> {
        let (head, incoming) = request.into_parts();
        let body = whole(incoming, BODY_LONGEST).await;
        self.answer_read(Request::from_parts(head, body)).await
    }

    /// The answer to one request whose body the one listener read (`serve::listen`): its reply, or its refusal with the code and the
    /// status of its class, recorded in the telemetry (`Front::respond`). Its time runs from the body read whole to its reply. The read
    /// holds the request as data, never a future, so this frame holds no route's future and the stack a request spends is the serving's
    /// alone.
    pub async fn answer_read(&self, request: Request<Result<Vec<u8>, Unread>>) -> Response<String> {
        let method = request.method().as_str().to_owned();
        let path = request.uri().path().to_owned();
        let origin = cors::origin_of(request.headers());
        if method == "OPTIONS" && cors::is_sign_in(&path) && let Some(origin) = &origin {
            return cors::preflight(origin);
        }
        let mut seen = telemetry::Seen::began(&method, &path, request.headers().get(USER_AGENT));
        let reply = match self.parsed(request) {
            Ok((parsed, door)) => self.entered(parsed, door, &mut seen).await,
            Err(refusal) => Err(refusal),
        };
        let response = self.respond(seen, reply).await;
        cors::answered(response, &path, origin.as_ref())
    }

    /// The answer to one request whose body did not come within the read deadline (`serve::listen`): refused `BodySlow`, recorded in the
    /// telemetry (`Front::respond`) as a timeout of its route under the wall its path names when the front holds it, and under no wall
    /// otherwise. Nothing of it was proven.
    pub async fn answer_late(&self, head: Parts) -> Response<String> {
        let path = head.uri.path().to_owned();
        let origin = cors::origin_of(&head.headers);
        let named = self.late_wall(&head).await;
        let seen = telemetry::Seen::began(head.method.as_str(), head.uri.path(), head.headers.get(USER_AGENT)).naming(named);
        let response = self.respond(seen, Err(Refusal::BodySlow)).await;
        cors::answered(response, &path, origin.as_ref())
    }

    /// The wall `head` names when the front holds it: its path's wall under its product when the product header matches the path's
    /// product (contract 28) and the wall is the product's, or the wall its path alone names (contract 27). A route that is unknown, a
    /// product header that is missing or of another product, or a wall the front holds not names no wall.
    async fn late_wall(&self, head: &Parts) -> Option<Uuid> {
        match Route::of(head.method.as_str(), head.uri.path()) {
            Ok(_route) => match Door::of(head.uri.path(), head.headers.get(PRODUCT_HEADER)) {
                Ok(Door::Product { product, wall }) => match self.product_of(wall).await {
                    Ok(Some(of)) if of == product => self.held(Some(wall)).await,
                    Ok(_other) => None,
                    Err(refused) => {
                        // Non-fatal: the refusal is the late body's answer already, and the wall's count is a meter of it.
                        named(format_args!("telemetry: the late body's wall could not be read: {refused:?}"));
                        None
                    }
                },
                Ok(Door::Unnamed) => match door::wall_of(head.uri.path()) {
                    Some(wall) => match path_id(wall) {
                        Ok(wall) => self.held(Some(wall)).await,
                        Err(_not_id) => None,
                    },
                    None => None,
                },
                Err(_refused) => None,
            },
            Err(_unknown) => None,
        }
    }
}
