//! The one blocking HTTP/1.1 request the `jowgik` commands that drive the front make (`deploy`, `found-under`): a request over its own
//! connection, closed after its reply, its body and its proof as JSON. The commands that make bytes only touch no network; these two read
//! the front's answers, which their next act depends on.

pub mod front;
pub mod reply;
mod sending;

pub use front::Front;
pub use reply::Reply;
