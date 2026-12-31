//! `GET /v1/walls/{wall}/kinds/{kind}/versions`: a kind's history and what it depends on (defects.md row 139).

use crate::asked::{field, list, request, text};
use crate::setup::{Ask, CIRCLE, NOTE, QUICK, Scene};
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::{Value, json};
use support::failure::Failure;

/// The read of the versions of the kind whose name the path's segment `segment` holds, on `wall`, with the query `query`.
fn versions_of(wall: Uuid, segment: &str, query: &str) -> Result<Ask, Failure> {
    request(wall, &format!("kinds/{segment}/versions{query}"), Asked::KindVersions)
}

/// The version and the carrying transaction of each version of an answer, in its order.
fn carried(answer: &Value) -> Result<Vec<(i64, String)>, Failure> {
    list(answer, "versions")?
        .iter()
        .map(|version| {
            let declared = field(version, "declared")?;
            Ok((field(declared, "version")?.as_i64().ok_or_else(|| Failure::missing("number of a version", declared))?, String::from(text(declared, "transaction")?)))
        })
        .collect()
}

/// The note's two versions are read latest first, each with the act that carried it, whole and one at a time, and the operation that
/// starts notes is the one kind that names it.
#[test]
fn correct_a_kinds_versions_are_read_latest_first_with_the_kinds_that_name_it() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    let [first, _circle, second, _quick] = scene.declared;
    let want = vec![(2, second.to_string()), (1, first.to_string())];
    let whole = scene.client.get(&scene.server, &versions_of(wall, NOTE, "")?)?;
    let answer = whole.answered("the note's versions")?;
    if carried(answer)? != want || field(answer, "dependents")? != &json!([QUICK]) || !text(answer, "next")?.is_empty() {
        return Err(Failure::unequal("the note's versions and the kind that names it", &(&want, QUICK), answer));
    }
    let latest = scene.client.get(&scene.server, &versions_of(wall, NOTE, "?limit=1")?)?;
    let page = latest.answered("the note's latest version")?;
    let next = text(page, "next")?;
    let earlier = scene.client.get(&scene.server, &versions_of(wall, NOTE, &format!("?limit=1&after={next}"))?)?;
    let last = earlier.answered("the note's first version")?;
    let paged: Vec<(i64, String)> = carried(page)?.into_iter().chain(carried(last)?).collect();
    if paged == want && text(last, "next")?.is_empty() { Ok(()) } else { Err(Failure::unequal("the note's versions, a page each", &want, &paged)) }
}

/// The operation names the kind its step starts, its name percent-encoded in the path; the circle, which names no member kind, names none.
#[test]
fn correct_a_kind_version_shows_the_kinds_it_depends_on() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    for (segment, want) in [(QUICK.replace(' ', "%20"), json!([{"kind": NOTE, "by": ["start"]}])), (String::from(CIRCLE), json!([]))] {
        let read = scene.client.get(&scene.server, &versions_of(wall, &segment, "")?)?;
        match list(read.answered("the versions of a kind")?, "versions")?.as_slice() {
            [version] if version.get("dependsOn") == Some(&want) => {}
            other => return Err(Failure::unequal("what the one version of a kind depends on", &want, &other).within(&segment)),
        }
    }
    Ok(())
}

/// A name no act carried, an `after` that is no version and a bad signature are each refused with their code.
#[test]
fn enforced_a_kinds_versions_are_refused_for_an_unknown_kind_and_a_page_that_is_none() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let wall = scene.client.wall;
    scene.client.get(&scene.server, &versions_of(wall, "Nothing", "")?)?.refused(404, "JG1529", "the versions of a kind nobody declared")?;
    scene.client.get(&scene.server, &versions_of(wall, NOTE, "?after=latest")?)?.refused(400, "JG1565", "the versions after a word")?;
    scene.client.forged(&scene.server, &versions_of(wall, NOTE, "")?)?.refused(403, "JG411", "the versions read with another secret")
}
