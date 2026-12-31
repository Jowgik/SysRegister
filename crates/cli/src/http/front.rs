//! The front at an address, and the one place the command names its routes: a route is the front's own (`serve::route::Route`), and its
//! path and headers are made here for every call.

use crate::Failure;
use crate::http::address::Address;
use crate::http::reply::Reply;
use crate::http::sending::Asked;
use crate::http::unanswered::Served;
use crate::http::under::Under;
use contract::wire::PROOF_HEADER;
use serde_json::Value;
use serve::route::{PRODUCT_HEADER, Route};

/// What the front's listing writes a wall's path with (`Route::path`).
const OF_WALLS: &str = "/v1/walls/";
/// What a product's walls are reached with, before the product's id.
const OF_PRODUCTS: &str = "/v1/products/";

/// The front at an address, and what its walls are reached under.
#[derive(Debug, Clone)]
pub struct Front {
    address: Address,
    under: Under,
}

impl Front {
    /// The front at `url`: `https://host`, or `http://host:port` on this machine. Its walls are reached alone until `reached` names their
    /// product.
    ///
    /// # Errors
    /// `Usage` for an address of neither form; `FrontUnreached` for plain http to another machine.
    pub fn at(url: &str) -> Result<Self, Failure> {
        Ok(Self { address: Address::parse(url, Served::Front)?, under: Under::Alone })
    }

    /// The same front, its walls reached under `under`.
    pub(crate) fn reached(self, under: Under) -> Self {
        Self { under, ..self }
    }

    /// `route` asked of the front, a wall's under what this front's walls are reached under, with the product header its path needs.
    ///
    /// # Errors
    /// As `send`.
    pub(crate) fn asked(&self, route: &Route<'_>, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let listed = route.path();
        match (&self.under, listed.strip_prefix(OF_WALLS)) {
            (Under::Product(product), Some(of_wall)) => {
                let product = product.to_string();
                let path = [OF_PRODUCTS, product.as_str(), "/walls/", of_wall].concat();
                self.sent(route.method(), &path, Some((PRODUCT_HEADER, product.as_str())), proof, body)
            }
            (Under::Product(_), None) | (Under::Alone, Some(_) | None) => self.sent(route.method(), &listed, None, proof, body),
        }
    }

    /// One request to `path` as it is written: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    ///
    /// # Errors
    /// `FrontUnreached` when the connection or the exchange fails, or the front kept silent past the server's own limits;
    /// `FrontReplyUnread` for a reply that is no HTTP reply with a JSON body.
    pub fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        self.sent(method, path, None, proof, body)
    }

    /// The one request to a front, with the product header and the proof when it has them.
    fn sent(&self, method: &str, path: &str, product: Option<(&str, &str)>, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let proof = proof.map(Value::to_string);
        let headers: Vec<(&str, &str)> = product.into_iter().chain(proof.as_deref().map(|text| (PROOF_HEADER, text))).collect();
        self.address.exchanged(Served::Front, &Asked { method, path, headers: &headers, body })
    }
}
