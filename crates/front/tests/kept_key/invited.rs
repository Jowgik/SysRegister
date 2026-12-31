//! A person invited to an organization, started as its developer with no organization of their own (docs/defects.md row 149; founder,
//! 2026-12-17: "yes." to "Should a brand-new signup who has an invitation be able to join without creating an organization first?").

use crate::Whole;
use crate::harness::{Reply, Server, Stores};
use crate::made::{Ids, PRODUCTS};
use base::id::{self, Uuid};
use serde_json::json;
use support::failure::Failure;

/// The front's code of an id another account, an owner or a member of another organization holds.
const TAKEN: &str = "JG1574";

/// The front's code of a developer who is not the owner of the product's organization.
const NOT_OWNED: &str = "JG1576";

/// The front's code of an organization the platform holds none of.
const ORGANIZATION_UNKNOWN: &str = "JG1625";

/// The invited start of `account` under the id `developer`, in `organization`: the front's answer.
pub(crate) fn invited(server: &Server<'_>, organization: Uuid, account: &str, developer: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("/v1/platform/organizations/{organization}/developers"), Some(&json!({"account": account, "developer": developer.to_string()})))
}

/// An invited person is started as a developer and joins the inviting organization's own membership node: no organization and no node is
/// made for them. They join its product, and own nothing of it: a delete and a rename they order are refused. The same start sent again
/// answers the same and starts nobody twice, and one that names no id is started under an id the engine issues.
#[test]
fn correct_an_invited_person_is_started_with_no_organization_of_their_own() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let whole = Whole::made(&server)?;
    let (wall, member) = (server.platform_wall()?, id::issue());
    let owner_start = whole.ids.start(&server, "dev@example.test", "Notes Inc")?;
    let started = invited(&server, whole.ids.organization, "invited@example.test", member)?;
    let want = json!({"developer": member.to_string(), "organization": whole.ids.organization.to_string(), "membership": owner_start.text("membership", "the owner's start")?});
    if started.status != 200 || started.body != want {
        return Err(Failure::unequal("the invited start", &want, &started));
    }
    let again = invited(&server, whole.ids.organization, "invited@example.test", member)?;
    if again.status != 200 || again.body != want {
        return Err(Failure::unequal("the invited start, sent again", &want, &again));
    }
    let issued = server.platform("POST", &format!("/v1/platform/organizations/{}/developers", whole.ids.organization), Some(&json!({"account": "next@example.test"})))?;
    let next = issued.id("developer", "an invited start that names no id")?;
    let held = (stores.units(wall, "Developer")?.len(), stores.units(wall, "Organization")?.len(), stores.nodes(wall)?);
    if held != (3, 1, 1) || next == member {
        return Err(Failure::unequal("the units held", "three developers in one organization with one membership node", &held));
    }
    for (order, body) in [("delete", json!({"developer": member.to_string()})), ("rename", json!({"developer": member.to_string(), "name": "Theirs"}))] {
        server.platform("POST", &format!("{PRODUCTS}/{}/{order}", whole.ids.product), Some(&body))?.refused(403, NOT_OWNED, &format!("a {order} ordered by an invited developer"))?;
    }
    Ok(())
}

/// An invited start is refused before any act for an organization the platform does not hold, for an id another account holds, for the id
/// of an owner, and for a member of another organization: no developer and no membership is made.
#[test]
fn enforced_an_invited_start_takes_nobodys_id_and_joins_no_unknown_organization() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let (first, second) = (Ids::issued(), Ids::issued());
    let _first = first.start(&server, "first@example.test", "First Inc")?.id("developer", "the first owner started")?;
    let _second = second.start(&server, "second@example.test", "Second Inc")?.id("developer", "the second owner started")?;
    let member = id::issue();
    let _member = invited(&server, first.organization, "invited@example.test", member)?.id("developer", "the member started")?;
    let wall = server.platform_wall()?;
    let before = (stores.units(wall, "Developer")?, stores.nodes(wall)?);
    invited(&server, id::issue(), "lost@example.test", id::issue())?.refused(404, ORGANIZATION_UNKNOWN, "an invited start in an organization nobody holds")?;
    invited(&server, first.organization, "other@example.test", member)?.refused(409, TAKEN, "an invited start under another account's id")?;
    invited(&server, first.organization, "second@example.test", second.developer)?.refused(409, TAKEN, "an invited start under an owner's id")?;
    invited(&server, second.organization, "invited@example.test", member)?.refused(409, TAKEN, "an invited start of another organization's member")?;
    let after = (stores.units(wall, "Developer")?, stores.nodes(wall)?);
    if after == before { Ok(()) } else { Err(Failure::unequal("the developers and the nodes, none made by a refused start", &before, &after)) }
}
