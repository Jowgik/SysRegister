//! An HTTP request taken apart into what the one reading of a request takes (`Parsed::read`).

use crate::body::body;
use crate::front::Front;
use crate::listen::Unread;
use crate::request::Parsed;
use crate::route;
use contract::refusal::Refusal;
use hyper::Request;
use hyper::body::Incoming;

impl Front {
    /// The request read into what it carries, per route.
    pub(crate) async fn parsed(&self, request: Request<Incoming>) -> Result<Parsed, Refusal> {
        let method = request.method().as_str().to_owned();
        let path = request.uri().path().to_owned();
        let query = request.uri().query().map(String::from);
        let target = match &query {
            Some(asked) => format!("{path}?{asked}"),
            None => path.clone(),
        };
        let header = request.headers().get(route::PROOF_HEADER).map(|value| value.as_bytes().to_vec());
        let origin = request.headers().get(route::ORIGIN_HEADER).cloned();
        let body = body(request.into_body()).await?;
        Ok(Parsed::read(&method, &path, &target, query.as_deref(), header.as_deref(), &body, self.platform.wall())?.on_page(origin.as_ref()))
    }

    /// The request whose body the one listener already read (`serve::listen`): the same reading, the body given rather than read here.
    pub(crate) async fn parsed_read(&self, request: Request<Result<Vec<u8>, Unread>>) -> Result<Parsed, Refusal> {
        let method = request.method().as_str().to_owned();
        let path = request.uri().path().to_owned();
        let query = request.uri().query().map(String::from);
        let target = match &query {
            Some(asked) => format!("{path}?{asked}"),
            None => path.clone(),
        };
        let header = request.headers().get(route::PROOF_HEADER).map(|value| value.as_bytes().to_vec());
        let origin = request.headers().get(route::ORIGIN_HEADER).cloned();
        let body = request.into_body().map_err(|unread| match unread {
            Unread::Broken => Refusal::BodyUnread,
            Unread::TooLong => Refusal::BodyTooLong,
        })?;
        Ok(Parsed::read(&method, &path, &target, query.as_deref(), header.as_deref(), &body, self.platform.wall())?.on_page(origin.as_ref()))
    }
}
