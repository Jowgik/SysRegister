//! Answers a browser's cross-origin sign-in (ADR 0005:71; docs/defects.md row 128): a page on the developer's own site calls
//! `POST /v1/products/{product}/walls/{wall}/sign-in` directly. The browser's preflight is answered here and the page's Origin is echoed on that
//! route's answers; the route itself still checks the page against the token key's allowed origins.

use crate::route::{ORIGIN_HEADER, Route, SIGN_IN_HEADERS};
use contract::refusal::Answered;
use hyper::header::{ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_MAX_AGE, HeaderValue, VARY};
use hyper::Response;

/// Whether `path` is the app user sign-in route, by either door of a wall's path (`route::door`).
pub(crate) fn is_sign_in(path: &str) -> bool {
    matches!(Route::of("POST", path), Ok(Route::SignIn { wall }) if !wall.is_empty())
}

/// The browser's preflight answer: 204 with its Origin allowed, POST and OPTIONS named, and the JSON content-type header and the product
/// header (`route::PRODUCT_HEADER`) allowed.
pub(crate) fn preflight(origin: &HeaderValue) -> Response<String> {
    let mut response = Response::new(String::new());
    *response.status_mut() = Answered::Empty.status();
    allow_origin(&mut response, origin);
    let _methods = response.headers_mut().insert(ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static("POST, OPTIONS"));
    let _headers = response.headers_mut().insert(ACCESS_CONTROL_ALLOW_HEADERS, HeaderValue::from_static(SIGN_IN_HEADERS));
    let _age = response.headers_mut().insert(ACCESS_CONTROL_MAX_AGE, HeaderValue::from_static("600"));
    response
}

/// The sign-in route's answer, given the browser's Origin when the request named one.
pub(crate) fn answered(mut response: Response<String>, path: &str, origin: Option<&HeaderValue>) -> Response<String> {
    if is_sign_in(path) && let Some(origin) = origin {
        allow_origin(&mut response, origin);
    }
    response
}

/// The Origin header a browser sends on a request.
pub(crate) fn origin_of(headers: &hyper::header::HeaderMap) -> Option<HeaderValue> {
    headers.get(ORIGIN_HEADER).cloned()
}

fn allow_origin(response: &mut Response<String>, origin: &HeaderValue) {
    let _allow = response.headers_mut().insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin.clone());
    let _vary = response.headers_mut().insert(VARY, HeaderValue::from_static("Origin"));
}
