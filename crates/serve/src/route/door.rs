//! The door a request reaches a wall by: under its product, as contract 28 has every path of a wall, or by the wall alone, as contract 27
//! had it. The second is deprecated and still served, as every version of Jowgik "passes through deprecation before retirement"
//! (docs/founder-rulings.md, 2026-11-18, "yes."; 2026-12-17: "we will do proper retirement and deprecation from now on").

use super::{FOUNDING, PRODUCT_HEADER, PRODUCTS, Route, V1, WALLS};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;
use hyper::header::HeaderValue;
use serde_json::{Value, json};

/// What the listing writes a wall's path with.
const UNDER_WALL: &str = "/v1/walls/{wall}/";
/// What the contract shows it with.
const UNDER_PRODUCT: &str = "/v1/products/{product}/walls/{wall}/";

/// The door of one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Door {
    /// The path names `wall` under `product`, and the product header names the same product. Whether the wall is the product's is judged
    /// once the request's proof held (`Front::entered`), so the answer tells nobody without a key of the wall whose it is.
    Product {
        /// The product.
        product: Uuid,
        /// The wall.
        wall: Uuid,
    },
    /// The path names no product: a wall by contract 27's path, a wall's founding, or no wall at all.
    Unnamed,
}

impl Door {
    /// The door of the request to `path`, whose product header is `header`.
    ///
    /// # Errors
    /// The path's refusal of an id; `ProductHeaderMissing` when the path names a product and the header is not sent;
    /// `ProductHeaderMismatch` when the header names another than the path, or no id.
    pub(crate) fn of(path: &str, header: Option<&HeaderValue>) -> Result<Self, Refusal> {
        let Some((product, wall)) = product_and_wall(path) else { return Ok(Self::Unnamed) };
        let (product, wall) = (wire::path_id(product)?, wire::path_id(wall)?);
        let header = header.ok_or(Refusal::ProductHeaderMissing)?;
        let text = header.to_str().map_err(|_not_text| Refusal::ProductHeaderMismatch)?;
        let named = wire::path_id(text).map_err(|_no_id| Refusal::ProductHeaderMismatch)?;
        if named == product { Ok(Self::Product { product, wall }) } else { Err(Refusal::ProductHeaderMismatch) }
    }
}

/// The wall `path` names for the product whose gate received the request `product`, when the request names one of its walls: under
/// its product and matching `product` with the product header, by contract 28, or by the wall's own segment, by contract 27. A path of
/// another product, a missing or different product header, or a wall text that is no id names no wall.
#[must_use]
pub fn attributed_wall(path: &str, product_header: Option<&str>, product: Uuid) -> Option<Uuid> {
    let header = match product_header {
        Some(text) => match HeaderValue::from_str(text) {
            Ok(value) => Some(value),
            Err(_not_text) => return None,
        },
        None => None,
    };
    match Door::of(path, header.as_ref()) {
        Ok(Door::Product { product: named, wall }) if named == product => Some(wall),
        Ok(Door::Unnamed) => {
            let text = wall_of(path)?;
            wire::path_id(text).into_iter().next()
        }
        Ok(Door::Product { .. }) | Err(_) => None,
    }
}

/// The wall `path` names, as text: under its product, or by the wall's own segment. The path is of a listed route that names a wall.
pub(crate) fn wall_of(path: &str) -> Option<&str> {
    if let Some((_product, wall)) = product_and_wall(path) {
        return Some(wall);
    }
    let segments: Vec<&str> = path.split('/').collect();
    if let ["", V1, WALLS, wall, ..] = segments.as_slice() {
        Some(*wall)
    } else {
        None
    }
}

/// The product and the wall `path` names, as text, when it names a wall under a product. A wall's founding has no such path: no product
/// states the wall before it is founded.
fn product_and_wall(path: &str) -> Option<(&str, &str)> {
    let segments: Vec<&str> = path.split('/').collect();
    if let ["", V1, PRODUCTS, product, WALLS, wall, named, ..] = segments.as_slice()
        && *named != FOUNDING
    {
        return Some((*product, *wall));
    }
    None
}

/// The segments of `path` as the listing writes them: a wall's path under its product without the two segments that name the product.
pub(super) fn listed(path: &str) -> Vec<&str> {
    let segments: Vec<&str> = path.split('/').collect();
    if let ["", V1, PRODUCTS, _product, of_wall @ ..] = segments.as_slice()
        && product_and_wall(path).is_some()
    {
        return ["", V1].into_iter().chain(of_wall.iter().copied()).collect();
    }
    segments
}

/// `text`, a listed path or a method and one, with its wall under its product; `None` for a path the contract shows as it is listed.
pub(super) fn under_product(text: &str) -> Option<String> {
    if text.contains(UNDER_WALL) && !text.ends_with(FOUNDING) { Some(text.replacen(UNDER_WALL, UNDER_PRODUCT, 1)) } else { None }
}

impl Route<'_> {
    /// The route's method and path as the contract shows them, by the door the request to `path` came through: the one name the telemetry
    /// counts it under, so the requests that still come by the deprecated paths are counted apart.
    pub(crate) fn named_by(&self, path: &str) -> String {
        let listed = self.template();
        match (product_and_wall(path), under_product(&listed)) {
            (Some(_named), Some(shown)) => shown,
            (Some(_), None) | (None, _) => listed,
        }
    }
}

/// The paths the contract lists as deprecated, each with what stands in its place.
pub(crate) fn deprecated() -> Value {
    json!([{
        "path": UNDER_WALL,
        "instead": UNDER_PRODUCT,
        "served": format!("as contract 27 served it, with no {PRODUCT_HEADER}; deprecated in contract 28 and retired by a later one; the founding is no part of it"),
    }])
}

#[cfg(test)]
mod tests {
    use super::{Door, Route, under_product};
    use base::id;
    use contract::refusal::Refusal;
    use hyper::header::HeaderValue;
    use support::failure::{Failure, same};

    fn header(text: &str) -> Result<HeaderValue, Failure> {
        HeaderValue::from_str(text).map_err(|refused| Failure::unequal("a header's value", text, &refused))
    }

    /// The two doors read one route, and the product's door holds the header to the path.
    #[test]
    fn enforced_the_product_header_is_the_paths_product() -> Result<(), Failure> {
        let (product, other, wall) = (id::issue(), id::issue(), id::issue());
        let (named, alone) = (format!("/v1/products/{product}/walls/{wall}/kinds"), format!("/v1/walls/{wall}/kinds"));
        let (own, another) = (header(&product.to_string())?, header(&other.to_string())?);
        let cases = [
            ("the path's product", Door::of(&named, Some(&own)), Ok(Door::Product { product, wall })),
            ("no header", Door::of(&named, None), Err(Refusal::ProductHeaderMissing)),
            ("another product", Door::of(&named, Some(&another)), Err(Refusal::ProductHeaderMismatch)),
            ("no id", Door::of(&named, Some(&header("shop")?)), Err(Refusal::ProductHeaderMismatch)),
            ("the wall alone", Door::of(&alone, None), Ok(Door::Unnamed)),
        ];
        for (what, got, want) in cases {
            let (got, want) = (got.map_err(|refused| refused.code()), want.map_err(|refused| refused.code()));
            same(what, &got, &want)?;
        }
        same("the route of the two doors", &Route::of("GET", &named)?, &Route::of("GET", &alone)?)
    }

    /// A founding is reached by the wall alone, and each other route of a wall is shown under its product.
    #[test]
    fn correct_every_path_of_a_wall_but_its_founding_is_under_its_product() -> Result<(), Failure> {
        let founding = format!("/v1/products/{}/walls/{}/founding", id::issue(), id::issue());
        match Route::of("POST", &founding) {
            Err(Refusal::RouteUnknown) => {}
            other => return Err(Failure::unequal("a founding under a product", &Refusal::RouteUnknown, &other)),
        }
        same("a founding shown under a product", &under_product("/v1/walls/{wall}/founding"), &None)?;
        same("the issue of a wall shown under a product", &under_product("/v1/walls"), &None)?;
        let shown = under_product("GET /v1/walls/{wall}/units/{unit}/nodes");
        same("the nodes route of a unit", &shown.as_deref(), &Some("GET /v1/products/{product}/walls/{wall}/units/{unit}/nodes"))
    }
}
