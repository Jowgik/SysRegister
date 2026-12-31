//! An HTTP request taken apart into what the one reading of a request takes (`Parsed::read`).

use crate::front::Front;
use crate::listen::Unread;
use crate::request::Parsed;
use crate::route::{self, door::Door};
use contract::refusal::Refusal;
use contract::wire::PROOF_HEADER;
use hyper::Request;

impl Front {
    /// The request, its body read by the one listener (`serve::listen`), read into what it carries, per route, and the door its path came
    /// through.
    pub(crate) fn parsed(&self, request: Request<Result<Vec<u8>, Unread>>) -> Result<(Parsed, Door), Refusal> {
        let method = request.method().as_str().to_owned();
        let path = request.uri().path().to_owned();
        let query = request.uri().query().map(String::from);
        let target = match &query {
            Some(asked) => format!("{path}?{asked}"),
            None => path.clone(),
        };
        let header = request.headers().get(PROOF_HEADER).map(|value| value.as_bytes().to_vec());
        let origin = request.headers().get(route::ORIGIN_HEADER).cloned();
        let product = request.headers().get(route::PRODUCT_HEADER).cloned();
        let body = request.into_body().map_err(|unread| match unread {
            Unread::Broken => Refusal::BodyUnread,
            Unread::TooLong => Refusal::BodyTooLong,
        })?;
        let parsed = Parsed::read(&method, &path, &target, query.as_deref(), header.as_deref(), &body, self.platform.wall())?.on_page(origin.as_ref());
        Ok((parsed, Door::of(&path, product.as_ref())?))
    }
}
